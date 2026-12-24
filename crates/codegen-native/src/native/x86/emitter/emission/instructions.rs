use super::*;
impl<'q> Emitting<'q> {
    fn prepare_fragment(&mut self, function: &Function, cold_pass: bool) -> Result<(), Error> {
        self.epilogue_ = crate::compat::cpp_try!(self.asm_.new_label());
        self.terminal_ = crate::compat::cpp_try!(self.asm_.new_label());
        self.terminal_used_ = false;
        self.tables_.clear();
        self.table_cursor_ = self.rodata_tables_.len();
        if !cold_pass {
            self.unwind_.saves.clear();
            self.unwind_.cold_entry = false;
            self.unwind_.push_end = 0;
            self.unwind_.frame_end = 0;
            self.unwind_.reserve_end = 0;
        } else if function.shrink_wrapped && !self.unwind_.cold_entry {
            self.unwind_.saves.clear();
            self.unwind_.reserve_end = 0;
        }
        self.unwind_.calls.clear();
        self.unwind_.pads.clear();
        self.unwind_.returns.clear();
        self.unwind_.prologues.clear();
        if cold_pass && function.shrink_wrapped && self.unwind_.cold_entry {
            crate::compat::cpp_try!(vector::push(
                &mut self.unwind_.prologues,
                unwind_facts::Prologue {
                    start: 0,
                    reserve_end: 0,
                    save_end: [0; 13],
                },
            ));
        }
        self.unwind_.adjusts.clear();
        self.unwind_.leave_end = 0;
        self.unwind_.pop_end = [0; 13];
        self.unwind_.ret_end = 0;
        self.rsp_shift_ = 0;
        let mut dynamic_stack = function.eh_records_pushed;
        let mut has_int_vec = false;
        let mut has_fp_vec = false;
        for inst in &function.insts {
            match inst.opcode() {
                Op::StackAlloc | Op::StackSave | Op::StackRestore => {
                    dynamic_stack = true;
                }
                Op::Vector if function.o3_layout => {
                    let vop = super::super::lowir_types_h::VectorOp(inst.sub);
                    if super::super::emitter_vector_cpp::vector_integer_domain(vop) {
                        has_int_vec = true;
                    } else if !matches!(
                        vop,
                        super::super::lowir_types_h::VectorOp::Pzero
                            | super::super::lowir_types_h::VectorOp::Fromi32
                            | super::super::lowir_types_h::VectorOp::Fromi64
                            | super::super::lowir_types_h::VectorOp::Toi32
                            | super::super::lowir_types_h::VectorOp::Toi64
                    ) {
                        has_fp_vec = true;
                    }
                }
                _ => {}
            }
        }
        self.dynamic_stack_ = dynamic_stack;
        self.v128_int_domain_ = function.o3_layout && has_int_vec && !has_fp_vec;
        self.omit_fp_ =
            function.omit_frame_pointer && !self.dynamic_stack_ && self.eh_model_ == EhModel::Host;
        self.unwind_.frameless = self.omit_fp_;
        self.current_ = 0;
        if !self.relax_pass_ {
            self.branch_offset_.clear();
            self.branch_label_.clear();
            self.loop_barriers_.clear();
        }
        self.frame_reserve(function);
        if !cold_pass && !function.shrink_wrapped {
            crate::compat::cpp_try!(self.prologue(function));
        }
        self.temp_homes_.clear();
        for binding in &function.bindings {
            if binding.kind != BindingKind::Slot
                && !binding.r#type.is_object()
                && binding.r#type.kind() != TypeKind::F80
                && binding.r#type.kind() != TypeKind::I128
            {
                crate::compat::cpp_try!(vector::push(
                    &mut self.emitter_.temp_homes_,
                    binding.offset,
                ));
            }
        }
        sort::sort(&mut self.temp_homes_, |a, b| a < b);

        Ok(())
    }
    pub(crate) fn encode(&mut self, function: &Function) -> Result<(), Error> {
        IndexSpace::with2(
            function.blocks.len(),
            function.insts.len(),
            |blks, insts| {
                let f_blocks = blks.slice(&function.blocks);
                let f_insts = insts.slice(&function.insts);
                self.locations_.clear();
                self.inline_modules_.clear();
                self.asm_.reset_labels();
                let frag_start = if self.split_active_ && self.split_cold_pass_ {
                    self.split_block_ as usize
                } else {
                    0
                };
                let frag_end = if self.split_active_ && !self.split_cold_pass_ {
                    self.split_block_ as usize
                } else {
                    blks.len()
                };
                let cold_pass = self.split_active_ && self.split_cold_pass_;
                crate::compat::cpp_try!(vector::assign(&mut self.emitter_.labels_, blks.len(), 0,));
                crate::compat::cpp_try!(vector::assign(
                    &mut self.emitter_.label_block_,
                    blks.len() + 2,
                    kNoId,
                ));
                {
                    let mut labels = blks.slice_mut(&mut self.emitter_.labels_);
                    for b in blks.iter() {
                        let lbl = crate::compat::cpp_try!(self.asm_.new_label());
                        labels[b] = lbl;
                        if (lbl as usize) < self.emitter_.label_block_.len() {
                            self.emitter_.label_block_[lbl as usize] = b.raw();
                        }
                    }
                }
                self.prepare_fragment(function, cold_pass)?;
                let mut shared_epilogue = false;
                let mut falls_through = true;
                let blocks = blks.len();
                const kUnresolved: u32 = 0xffff_ffff;
                const kWalking: u32 = 0xffff_fffe;
                crate::compat::cpp_try!(vector::assign(
                    &mut self.emitter_.chain_end_,
                    blocks,
                    kUnresolved,
                ));
                {
                    let mut chain_end = blks.slice_mut(&mut self.emitter_.chain_end_);
                    let mut chain = blks.bounded_vec(&mut self.emitter_.chain_);
                    for b in blks.range(frag_start as u32, frag_end as u32) {
                        let mut t = b;
                        chain.clear();
                        while chain_end[t] == kUnresolved
                            && !function.branches_laid_out
                            && t.raw() != frag_start as u32
                        {
                            let block = &f_blocks[t];
                            if block.count != 1 {
                                break;
                            }
                            let first_inst = &f_insts[insts.get(block.first).must()];
                            if first_inst.opcode() != Op::Jmp {
                                break;
                            }
                            let target = first_inst.ops[0].symbol;
                            if target < frag_start as u32 || target >= frag_end as u32 {
                                break;
                            }
                            chain_end[t] = kWalking;
                            crate::compat::cpp_try!(chain.push(t));
                            t = blks.get(target).must();
                        }
                        let cur = chain_end[t];
                        let end = if cur == kUnresolved {
                            chain_end[t] = t.raw();
                            t.raw()
                        } else if cur == kWalking {
                            kNoChainEnd
                        } else {
                            cur
                        };
                        for &c in chain.as_slice() {
                            chain_end[c] = end;
                        }
                    }
                }
                crate::compat::cpp_try!(vector::resize(&mut self.emitter_.block_start_, blocks, 0));
                crate::compat::cpp_try!(vector::assign(
                    &mut self.emitter_.next_emitted_,
                    blocks + 1,
                    frag_end as u32,
                ));
                {
                    let chain_end = blks.slice(&self.emitter_.chain_end_);
                    let mut labels = blks.slice_mut(&mut self.emitter_.labels_);
                    let mut next_emitted = blks.slice_mut(&mut self.emitter_.next_emitted_);
                    let mut next_b = frag_end as u32;
                    for b in blks.range(frag_start as u32, frag_end as u32).rev() {
                        let ce = chain_end[b];
                        if ce != b.raw() && ce != kNoChainEnd {
                            let target_label = labels[blks.get(ce).must()];
                            labels[b] = target_label;
                        } else {
                            next_b = b.raw();
                        }
                        next_emitted[b] = next_b;
                    }
                }
                let f_insts_slice = f_insts.as_slice();
                let mut aligned_head = -1;
                for b in blks.range(frag_start as u32, frag_end as u32) {
                    let block = &f_blocks[b];
                    let ce = blks.slice(&self.emitter_.chain_end_)[b];
                    if ce != b.raw() && ce != kNoChainEnd {
                        continue;
                    }
                    if !self.emitter_.relax_pass_ {
                        let pos = self.asm_.size() as i32;
                        blks.slice_mut(&mut self.emitter_.block_start_)[b] = pos;
                    } else if !block.fallen_into {
                        let block_start = blks.slice(&self.emitter_.block_start_)[b];
                        let head = algorithm::lower_bound(
                            &self.emitter_.loop_heads_,
                            &block_start,
                            &|a, b| a < b,
                        );
                        if self.emitter_.loop_heads_.get(head).copied() == Some(block_start)
                            && self.emitter_.loop_padded_.get(head).copied() == Some(1)
                            && aligned_head != block_start
                        {
                            let pad = self.loop_pad(head, self.asm_.size() as u64);
                            self.asm_.nops(pad)?;
                            let chain_end = blks.slice(&self.emitter_.chain_end_);
                            let block_starts = blks.slice(&self.emitter_.block_start_);
                            let labels = blks.slice(&self.emitter_.labels_);
                            for prior in blks.range(frag_start as u32, b.raw()).rev() {
                                let pce = chain_end[prior];
                                if pce != prior.raw() && pce != kNoChainEnd {
                                    continue;
                                }
                                if block_starts[prior] != block_start {
                                    break;
                                }
                                self.asm_.bind(labels[prior]);
                            }
                            aligned_head = block_start;
                        }
                    }
                    let block_insts: &[Inst] = if block.count == 0 {
                        &[]
                    } else {
                        let start = block.first as usize;
                        let end = start.wrapping_add(block.count as usize);
                        f_insts_slice.get(start..end).must()
                    };
                    falls_through = true;
                    if let Some(last_inst) = block_insts.last() {
                        let last = last_inst.opcode();
                        falls_through = last != Op::Ret
                            && last != Op::FRet
                            && last != Op::Jmp
                            && last != Op::JumpTable
                            && last != Op::TailJump
                            && last != Op::Throw
                            && last != Op::Resume
                            && last != Op::Trap;
                    }
                    shared_epilogue = crate::compat::cpp_try!(self.encode_block_instructions(
                        function,
                        (blks, b),
                        block,
                        block_insts,
                        frag_end,
                        shared_epilogue
                    ));
                }
                if self.split_active_ && !self.split_cold_pass_ && falls_through {
                    let target =
                        blks.slice(&self.emitter_.labels_)[blks.get(self.split_block_).must()];
                    crate::compat::cpp_try!(self.branch(CC_O, false, target));
                    falls_through = false;
                }
                let epilogue = self.epilogue_;
                self.asm_.bind(epilogue);
                if shared_epilogue || falls_through {
                    crate::compat::cpp_try!(self.epilogue(function));
                }
                if self.terminal_used_ {
                    crate::compat::cpp_try!(self.resume_terminal(function));
                }
                if self.eh_model_ == EhModel::Host && self.code_options_.unwind_tables {
                    let size = self.asm_.size().wrapping_sub(self.base_ as u32);
                    self.unwind_.size = size;
                    let base = self.emitter_.base_;
                    let labels = blks.slice(&self.emitter_.labels_);
                    for landing in &function.eh.landings {
                        let pad = if landing.pad == kNoId {
                            0
                        } else {
                            let label_id = labels[blks.get(landing.pad).must()];
                            (self.asm_.label_position(label_id) as u64).wrapping_sub(base) as u32
                        };
                        crate::compat::cpp_try!(vector::push(&mut self.emitter_.unwind_.pads, pad));
                    }
                }
                crate::compat::cpp_try!(self.emit_tables(function));
                Ok(())
            },
        )
    }

    fn encode_block_instructions<'b>(
        &mut self,
        function: &Function,
        (blks, b): (IndexSpace<'b>, crate::compat::indexed::ValidIdx<'b>),
        block: &crate::mir_h::Block,
        block_insts: &[Inst],
        blocks: usize,
        mut shared_epilogue: bool,
    ) -> Result<bool, Error> {
        self.asm_.bind(blks.slice(&self.emitter_.labels_)[b]);
        if self.emitter_.rsp_shift_ != 0 {
            self.emitter_.rsp_shift_ = 0;
            let end = self.asm_.size().wrapping_sub(self.emitter_.base_ as u32);
            crate::compat::cpp_try!(vector::push(
                &mut self.emitter_.unwind_.adjusts,
                unwind_facts::Adjust { end, args: 0 },
            ));
        }
        self.emitter_.carries_.clear();
        self.emitter_.scratch_imm_reg_ = kNoReg;
        self.emitter_.block_first_ = block.first;
        let next = self
            .emitter_
            .next_emitted_
            .get(b.usize() + 1)
            .copied()
            .must();
        let is_last_block = next as usize == blocks;
        let next_label = if is_last_block {
            self.emitter_.epilogue_
        } else {
            blks.slice(&self.emitter_.labels_)[blks.get(next).must()]
        };
        let mut rem = block_insts;
        let mut inst_index = block.first;
        while let Some((inst, after)) = rem.split_first() {
            rem = after;
            let index = inst_index;
            inst_index = inst_index.wrapping_add(1);
            if inst.location != 0 {
                crate::compat::cpp_try!(self.code_location(function, inst));
            }
            if crate::compat::cpp_try!(self.carried_reload(inst)) {
                self.emitter_.scratch_imm_reg_ = kNoReg;
                crate::compat::cpp_try!(self.track_carries(inst, after));
                continue;
            }
            crate::compat::cpp_try!(self.track_carries(inst, after));
            if inst.opcode() == Op::Jcc
                && let [tail] = after
                && !is_last_block
                && tail.opcode() == Op::Jmp
                && self
                    .emitter_
                    .labels_
                    .get(inst.ops[0].symbol as usize)
                    .copied()
                    .must()
                    == next_label
            {
                let target = self
                    .emitter_
                    .labels_
                    .get(tail.ops[0].symbol as usize)
                    .copied()
                    .must();
                crate::compat::cpp_try!(self.branch(invert(Cond(inst.sub)), true, target,));
                break;
            }
            if inst.opcode() == Op::Jmp
                && !is_last_block
                && self
                    .emitter_
                    .labels_
                    .get(inst.ops[0].symbol as usize)
                    .copied()
                    .must()
                    == next_label
            {
                continue;
            }
            let last_in_block = after.is_empty();
            if (inst.opcode() == Op::Ret && (inst.flags & MF_FRAMELESS.0) == 0)
                || inst.opcode() == Op::FRet
            {
                shared_epilogue |=
                    !function.duplicate_epilogues || (is_last_block && last_in_block);
            }
            self.emitter_.inst_index_ = index;
            let keeps_r11 = !self.i386()
                && !(inst.nops >= 1
                    && inst.ops[0].kind == OperandKind::Reg
                    && inst.ops[0].reg == R11)
                && match inst.opcode() {
                    Op::Add
                    | Op::Sub
                    | Op::Or
                    | Op::And
                    | Op::Xor
                    | Op::Adc
                    | Op::Sbb
                    | Op::Cmp
                    | Op::Test
                    | Op::Bt
                    | Op::Store
                    | Op::Load
                    | Op::Neg
                    | Op::Not
                    | Op::Shl
                    | Op::Shr
                    | Op::Sar
                    | Op::Rol
                    | Op::Ror
                    | Op::Movzx
                    | Op::Sext
                    | Op::Zext
                    | Op::Setcc
                    | Op::Cmov
                    | Op::Bsf
                    | Op::Bsr
                    | Op::Popcnt
                    | Op::Bswap
                    | Op::Nop => true,
                    Op::Mov => inst.ops[1].kind != OperandKind::Symbol,
                    Op::Lea => inst.ops[1].symbol == kNoId,
                    _ => false,
                };
            crate::compat::cpp_try!(self.instruction(
                function,
                inst,
                index,
                is_last_block && last_in_block,
            ));
            if !keeps_r11 {
                self.emitter_.scratch_imm_reg_ = kNoReg;
            }
            if self.emitter_.pending_copy_ != kNoReg {
                let scratch = self.emit_scratch();
                let pending = self.emitter_.pending_copy_;
                crate::compat::cpp_try!(self.asm_.mov_rr(scratch, pending));
                self.emitter_.pending_copy_ = kNoReg;
                self.emitter_.scratch_imm_reg_ = kNoReg;
            }
        }

        Ok(shared_epilogue)
    }

    pub(crate) fn jump_table(&mut self, inst: &Inst) -> Result<(), Error> {
        let idx = inst.ops[0].reg;
        let table = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
        let (pending, at) = if self.rodata_tables_active_ {
            let sym = if self.table_cursor_ < self.table_syms_.len() {
                self.table_syms_[self.table_cursor_]
            } else {
                let s = crate::compat::cpp_try!(self.image().add_symbol());
                crate::compat::cpp_try!(vector::push(&mut self.emitter_.table_syms_, s));
                s
            };
            self.table_cursor_ += 1;
            (
                PendingTable {
                    label: sym,
                    first: inst.aux,
                    count: inst.aux2,
                },
                RM::rip(sym, 0),
            )
        } else {
            let lbl = crate::compat::cpp_try!(self.asm_.new_label());
            let defaults = RM::default();
            (
                PendingTable {
                    label: lbl,
                    first: inst.aux,
                    count: inst.aux2,
                },
                RM {
                    is_reg: false,
                    label: lbl,
                    ..defaults
                },
            )
        };
        crate::compat::cpp_try!(vector::push(&mut self.tables_, pending));
        let target = if idx == self.select_scratch() || idx == self.emit_scratch() {
            idx
        } else {
            crate::compat::cpp_try!(self.scratch(inst, table))
        };
        crate::compat::cpp_try!(self.asm_.lea(table, &at));
        crate::compat::cpp_try!(
            self.asm_
                .mov_load(target, &RM::m(table, 0, idx, 4), 4, true)
        );
        crate::compat::cpp_try!(self.asm_.alu_rr(0, target, &RM::r(table), 8));
        self.indirect_transfer(&RM::r(target), false, false)?;
        Ok(())
    }
    pub(crate) fn emit_tables(&mut self, function: &Function) -> Result<(), Error> {
        if self.tables_.is_empty() || self.rodata_tables_active_ {
            return Ok(());
        }
        while !self.asm_.size().is_multiple_of(4) {
            crate::compat::cpp_try!(self.asm_.byte(0xcc));
        }
        let labels = self.emitter_.labels_.as_slice();
        for pending in &self.emitter_.tables_ {
            self.asm_.bind(pending.label);
            let start = pending.first as usize;
            let end = start.wrapping_add(pending.count as usize);
            for &target_block in function.jump_targets.get(start..end).must() {
                let target_label = labels.get(target_block as usize).copied().must();
                crate::compat::cpp_try!(self.asm_.label_offset32(target_label, pending.label));
            }
        }
        Ok(())
    }
    pub(crate) fn frame_reserve(&mut self, function: &Function) {
        let saved = function.preserve_mask.count_ones();
        self.unwind_.reserve = 0;
        self.save_shift_ = 0;
        self.frame_top_ = 0;
        if !self.omit_fp_ {
            return;
        }
        self.save_shift_ = if saved == 0 {
            0
        } else {
            (8u32.wrapping_mul(saved).wrapping_sub(8).wrapping_add(15) & !15u32) as i32
        };
        let leaf = !self.calls_out_;
        self.unwind_.reserve = if leaf {
            function
                .stack_size
                .wrapping_add(8)
                .wrapping_add(self.save_shift_ as u32)
                .wrapping_sub(16u32.wrapping_mul(saved))
        } else {
            function
                .stack_size
                .wrapping_add(8)
                .wrapping_sub(8u32.wrapping_mul(saved))
        };
        if frameless_body(function) {
            self.unwind_.reserve = if leaf || saved % 2 == 1 { 0 } else { 8 };
        }
        if self.red_zone_
            && leaf
            && saved == 0
            && function.assembly.is_null()
            && function.stack_size <= 120
        {
            self.unwind_.reserve = 0;
        }
        self.frame_top_ = 8u32
            .wrapping_add(8u32.wrapping_mul(saved))
            .wrapping_add(self.unwind_.reserve) as i32;
    }
    pub(super) fn i386_call_padding(&self) -> u32 {
        let alignment = u32::from(self.code_options_.stack_alignment);
        if self.i386() {
            alignment.wrapping_sub(8) & alignment.wrapping_sub(1)
        } else {
            0
        }
    }
    pub(crate) fn prologue(&mut self, function: &Function) -> Result<(), Error> {
        let base = self.base_ as u32;
        let order = [
            RBX, R12, R13, R14, R15, RBP, RCX, RDX, RSI, R8, R9, R10, R11,
        ];
        let legacy_order = [RBX, RSI, RDI];
        let word: u32 = if self.i386() { 4 } else { 8 };
        let save_order = if self.i386() {
            &legacy_order[..]
        } else if function.preserve_mask & kCallerSavedGprs != 0 {
            &order[..]
        } else {
            &order[..6]
        };
        let saved = function.preserve_mask.count_ones();
        let first = self.unwind_.prologues.is_empty();
        let mut at = unwind_facts::Prologue {
            start: self.asm_.size().wrapping_sub(base),
            reserve_end: 0,
            save_end: [0; 13],
        };
        if !self.omit_fp_ {
            crate::compat::cpp_try!(self.asm_.push(RBP));
            self.unwind_.push_end = self.asm_.size().wrapping_sub(base);
            // Use the register-store encoding that static stack analysers track.
            crate::compat::cpp_try!(self.asm_.mov_store(&RM::r(RBP), RSP, 8));
            self.unwind_.frame_end = self.asm_.size().wrapping_sub(base);
            let storage = function
                .stack_size
                .wrapping_add(self.i386_call_padding())
                .wrapping_sub(word.wrapping_mul(saved));
            if storage != 0 {
                crate::compat::cpp_try!(self.asm_.alu_ri(5, &RM::r(RSP), i64::from(storage), word));
            }
        }
        let mut offset = if self.omit_fp_ {
            8
        } else {
            (function.preserve_offset + word.wrapping_mul(saved) as i32)
                - self.i386_call_padding() as i32
        };
        let mut pushed = 0;
        for &reg in save_order.iter().rev() {
            if (function.preserve_mask & (1u32 << reg)) == 0 {
                continue;
            }
            crate::compat::cpp_try!(self.asm_.push(reg));
            offset -= word as i32;
            if let Some(slot) = at.save_end.get_mut(pushed) {
                *slot = self.asm_.size().wrapping_sub(base);
            }
            pushed += 1;
            if self.eh_model_ == EhModel::Host && self.code_options_.unwind_tables && first {
                let end = self.asm_.size().wrapping_sub(base);
                crate::compat::cpp_try!(vector::push(
                    &mut self.emitter_.unwind_.saves,
                    unwind_facts::Save { end, reg, offset },
                ));
            }
        }
        if self.omit_fp_ {
            let reserve = self.unwind_.reserve;
            if reserve == 8 {
                crate::compat::cpp_try!(self.asm_.push(RAX));
            } else if reserve != 0 {
                crate::compat::cpp_try!(self.asm_.alu_ri(5, &RM::r(RSP), reserve as i64, 8));
            }
            at.reserve_end = self.asm_.size().wrapping_sub(base);
            if first {
                self.unwind_.reserve_end = at.reserve_end;
            }
        }
        if function.aligned_base != 0 {
            crate::compat::cpp_try!(self.asm_.lea(
                R12,
                &RM::m(
                    RBP,
                    function.aligned_disp + function.aligned_base as i32 - 1,
                    kNoReg,
                    1,
                ),
            ));
            crate::compat::cpp_try!(self.asm_.alu_ri(
                4,
                &RM::r(R12),
                -(function.aligned_base as i64),
                8,
            ));
        }
        if function.shrink_wrapped {
            crate::compat::cpp_try!(vector::push(&mut self.unwind_.prologues, at));
        }
        Ok(())
    }
    pub(crate) fn epilogue_body(
        &mut self,
        function: &Function,
        pop_end: &mut [u32; 13],
    ) -> Result<u32, Error> {
        let order = [
            RBX, R12, R13, R14, R15, RBP, RCX, RDX, RSI, R8, R9, R10, R11,
        ];
        let legacy_order = [RBX, RSI, RDI];
        let save_order = if self.i386() {
            &legacy_order[..]
        } else if function.preserve_mask & kCallerSavedGprs != 0 {
            &order[..]
        } else {
            &order[..6]
        };
        if function.preserve_mask != 0 && self.dynamic_stack_ {
            let pad = self.i386_call_padding() as i32;
            crate::compat::cpp_try!(
                self.asm_
                    .lea(RSP, &RM::m(RBP, function.preserve_offset - pad, kNoReg, 1),)
            );
        }
        if self.omit_fp_ && self.unwind_.reserve != 0 {
            let reserve = self.unwind_.reserve as i64;
            crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(RSP), reserve, 8));
        }
        let base = self.base_ as u32;
        let mut released = self.asm_.size().wrapping_sub(base);
        let mut pops = 0;
        for &reg in save_order {
            if function.preserve_mask & (1u32 << reg) != 0 {
                crate::compat::cpp_try!(self.asm_.pop(reg));
                if let Some(slot) = pop_end.get_mut(pops) {
                    *slot = self.asm_.size().wrapping_sub(base);
                }
                pops += 1;
            }
        }
        if !self.omit_fp_ {
            if function.stack_size == 0
                && function.preserve_mask == 0
                && !self.dynamic_stack_
                && function.assembly.is_null()
                && self.i386_call_padding() == 0
            {
                crate::compat::cpp_try!(self.asm_.pop(RBP));
            } else {
                crate::compat::cpp_try!(self.asm_.word_prefix());
                crate::compat::cpp_try!(self.asm_.byte(0xc9));
            }
            released = self.asm_.size().wrapping_sub(base);
        }
        Ok(released)
    }
    pub(crate) fn epilogue(&mut self, function: &Function) -> Result<(), Error> {
        let mut pop_end = self.unwind_.pop_end;
        let leave_end = crate::compat::cpp_try!(self.epilogue_body(function, &mut pop_end));
        self.unwind_.pop_end = pop_end;
        self.unwind_.leave_end = leave_end;
        crate::compat::cpp_try!(self.asm_.ret());
        let ret_end = self.asm_.size().wrapping_sub(self.base_ as u32);
        self.unwind_.ret_end = ret_end;
        Ok(())
    }
    pub(crate) fn argument_area(&mut self, inst: &Inst) -> Result<(), Error> {
        if !self.omit_fp_
            || inst.ops[0].kind != OperandKind::Reg
            || inst.ops[0].reg != RSP
            || inst.ops[1].kind != OperandKind::Imm
        {
            return Ok(());
        }
        self.rsp_shift_ += if inst.opcode() == Op::Sub {
            inst.ops[1].imm
        } else {
            -inst.ops[1].imm
        } as i32;
        let end = self.asm_.size().wrapping_sub(self.base_ as u32);
        let args = self.rsp_shift_ as u32;
        crate::compat::cpp_try!(vector::push(
            &mut self.emitter_.unwind_.adjusts,
            unwind_facts::Adjust { end, args },
        ));
        Ok(())
    }
    pub(crate) fn shift(&mut self, inst: &Inst) -> Result<(), Error> {
        {
            let a = &inst.ops[0];
            let b = &inst.ops[1];
            let digit = match inst.opcode() {
                Op::Shl => 4,
                Op::Shr => 5,
                Op::Sar => 7,
                Op::Rol => 0,
                _ => 1,
            };
            let w = if inst.r#type == TypeKind::U32 { 4 } else { 8 };
            if b.kind == OperandKind::Imm {
                if b.imm & (w * 8 - 1) as i64 != 0 {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.shift_ri(
                        digit,
                        &loc,
                        (b.imm & (w * 8 - 1) as i64) as u32,
                        w,
                    ));
                }
            } else {
                let loc = crate::compat::cpp_try!(self.rm(a));
                crate::compat::cpp_try!(self.asm_.shift_cl(digit, &loc, w));
            }
            Ok(())
        }
    }
    pub(crate) fn ret(
        &mut self,
        function: &Function,
        inst: &Inst,
        last: bool,
    ) -> Result<(), Error> {
        let a = &inst.ops[0];
        if !self.relax_pass_ {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().returns = self.stats().returns.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().returns.pre_increment();
            }
        }
        if inst.nops == 1 && a.kind == OperandKind::Reg {
            if is_xmm(a.reg) {
                if a.reg != XMM0 {
                    crate::compat::cpp_try!(self.asm_.sse(0, 0x28, XMM0, &RM::r(a.reg), false,));
                }
            } else if narrow_integer(inst.r#type) && a.reg != RAX {
                crate::compat::cpp_try!(self.asm_.mov_load(RAX, &RM::r(a.reg), 4, false));
            } else {
                crate::compat::cpp_try!(self.asm_.mov_rr(RAX, a.reg));
            }
        }
        if inst.flags & MF_FRAMELESS.0 != 0 {
            crate::compat::cpp_try!(self.asm_.ret());
            return Ok(());
        }
        self.return_jump(function, last)
    }
    pub(crate) fn return_jump(&mut self, function: &Function, last: bool) -> Result<(), Error> {
        if last {
            return Ok(());
        }
        if !function.duplicate_epilogues {
            let epilogue = self.epilogue_;
            crate::compat::cpp_try!(self.branch(CC_O, false, epilogue));
            return Ok(());
        }
        // Unwritten local pop slots are indeterminate in C++. Initialize Rust's
        // unused tail only; consumers must read exactly popcount(mask) entries.
        let mut ret = unwind_facts::Epilogue {
            leave_end: 0,
            ret_end: 0,
            thunk_capture: 0,
            pop_end: [0; 13],
        };
        ret.leave_end = crate::compat::cpp_try!(self.epilogue_body(function, &mut ret.pop_end));
        crate::compat::cpp_try!(self.asm_.ret());
        ret.ret_end = self.asm_.size().wrapping_sub(self.base_ as u32);
        crate::compat::cpp_try!(vector::push(&mut self.unwind_.returns, ret));
        Ok(())
    }
    pub(crate) fn tail_jump(&mut self, function: &Function, inst: &Inst) -> Result<(), Error> {
        let target = &inst.ops[0];
        if target.kind == OperandKind::Reg {
            let scratch = self.emit_scratch();
            crate::compat::cpp_try!(self.asm_.mov_rr(scratch, target.reg));
        } else if target.kind == OperandKind::Mem {
            let loc = crate::compat::cpp_try!(self.rm(target));
            let scratch = self.emit_scratch();
            crate::compat::cpp_try!(self.asm_.mov_load(scratch, &loc, 8, false));
        }
        let frameless = inst.flags & MF_FRAMELESS.0 != 0;
        let mut ret = unwind_facts::Epilogue {
            leave_end: 0,
            ret_end: 0,
            thunk_capture: 0,
            pop_end: [0; 13],
        };
        if !frameless {
            ret.leave_end = crate::compat::cpp_try!(self.epilogue_body(function, &mut ret.pop_end));
        }
        if target.kind == OperandKind::Symbol {
            crate::compat::cpp_try!(self.asm_.jmp_symbol(target.symbol));
        } else {
            let scratch = self.emit_scratch();
            ret.thunk_capture = self.indirect_transfer(&RM::r(scratch), false, true)?;
        }
        if !frameless {
            ret.ret_end = self.asm_.size().wrapping_sub(self.base_ as u32);
            crate::compat::cpp_try!(vector::push(&mut self.unwind_.returns, ret));
        }
        if !self.relax_pass_ {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().tail_jumps = self.stats().tail_jumps.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().tail_jumps.pre_increment();
            }
        }
        Ok(())
    }
    pub(super) fn inline_thunk(&mut self, reg: Reg, call: bool, tail: bool) -> Result<u32, Error> {
        let record_stack = |emitter: &mut Self, bytes: u32| -> Result<(), Error> {
            if emitter.omit_fp_ && !tail {
                let end = emitter.asm_.size().wrapping_sub(emitter.base_ as u32);
                let args = (emitter.rsp_shift_ as u32).wrapping_add(bytes);
                vector::push(
                    &mut emitter.emitter_.unwind_.adjusts,
                    unwind_facts::Adjust { end, args },
                )?;
            }
            Ok(())
        };
        let invoke = if call {
            self.asm_.new_label()?
        } else {
            kNoLabel
        };
        let thunk = if call {
            self.asm_.new_label()?
        } else {
            kNoLabel
        };
        if call {
            self.asm_.jmp_short(invoke)?;
            self.asm_.bind(thunk);
            record_stack(self, 8)?;
        }
        let target = self.asm_.new_label()?;
        self.asm_.call_label(target)?;
        let capture = self.asm_.size().wrapping_sub(self.base_ as u32);
        record_stack(self, if call { 16 } else { 8 })?;
        let stall = self.asm_.new_label()?;
        self.asm_.bind(stall);
        self.asm_.byte(0xf3)?;
        self.asm_.byte(0x90)?; // pause
        self.asm_.byte(0x0f)?;
        self.asm_.byte(0xae)?;
        self.asm_.byte(0xe8)?; // lfence
        self.asm_.jmp_short(stall)?;
        self.asm_.bind(target);
        self.asm_.mov_store(&RM::m(RSP, 0, kNoReg, 1), reg, 8)?;
        self.asm_.ret()?;
        if call {
            self.asm_.bind(invoke);
            record_stack(self, 0)?;
            self.asm_.call_label(thunk)?;
        } else {
            record_stack(self, 0)?;
        }
        Ok(if tail { capture } else { 0 })
    }
    pub(super) fn indirect_transfer(
        &mut self,
        target: &RM,
        call: bool,
        tail: bool,
    ) -> Result<u32, Error> {
        if self.code_options_.indirect_branch == IndirectBranch::Keep
            && !self.code_options_.indirect_register_only
        {
            if call {
                self.asm_.call_rm(target)?;
            } else {
                self.asm_.jmp_rm(target)?;
            }
            return Ok(0);
        }
        // A call changes RSP before its thunk could read a stack operand.
        let reg = if target.is_reg && target.reg != RSP {
            target.reg
        } else {
            self.emit_scratch()
        };
        if !target.is_reg {
            self.asm_.mov_load(reg, target, 8, false)?;
        } else if reg != target.reg {
            self.asm_.mov_rr(reg, target.reg)?;
        }
        if self.code_options_.indirect_branch == IndirectBranch::InlineThunk {
            return self.inline_thunk(reg, call, tail);
        }
        if self.code_options_.indirect_branch == IndirectBranch::ExternalThunk {
            if self.code_options_.indirect_thunk_cs_prefix && reg >= R8 {
                self.asm_.byte(0x2e)?;
            }
            let base = self.runtime().indirect_thunk_base;
            let symbol = base.wrapping_add(u32::from(reg));
            if call {
                self.asm_.call_symbol(symbol)?;
            } else {
                self.asm_.jmp_symbol(symbol)?;
            }
        } else if call {
            self.asm_.call_rm(&RM::r(reg))?;
        } else {
            self.asm_.jmp_rm(&RM::r(reg))?;
        }
        Ok(0)
    }
    pub(crate) fn call(&mut self, inst: &Inst) -> Result<(), Error> {
        let done = if inst.flags & MF_STRLEN_PREFIX.0 != 0 {
            crate::compat::cpp_try!(self.strlen_prefix())
        } else {
            u32::MAX
        };
        self.loop_barrier()?;
        let begin = self.asm_.size().wrapping_sub(self.base_ as u32);
        let target = &inst.ops[0];
        if target.kind == OperandKind::Symbol {
            let got = self.runtime().i386_got;
            if got != kNoLabel {
                crate::compat::cpp_try!(self.asm_.i386_got(RBX, got));
            }
            crate::compat::cpp_try!(self.asm_.call_symbol(target.symbol));
        } else {
            let loc = crate::compat::cpp_try!(self.rm(target));
            self.indirect_transfer(&loc, true, false)?;
        }
        if done != u32::MAX {
            self.asm_.bind(done);
        }
        if self.eh_model_ == EhModel::Host
            && self.code_options_.unwind_tables
            && (inst.eh != 0 || inst.flags & MF_UNWIND_NO.0 == 0)
        {
            let end = self.asm_.size().wrapping_sub(self.base_ as u32);
            crate::compat::cpp_try!(vector::push(
                &mut self.emitter_.unwind_.calls,
                unwind_facts::CallSite {
                    begin,
                    end,
                    landing: inst.eh,
                    args: inst.aux2.wrapping_add(15) & !15u32,
                },
            ));
        }
        Ok(())
    }
    pub(crate) fn strlen_prefix(&mut self) -> Result<u32, Error> {
        let call = crate::compat::cpp_try!(self.asm_.new_label());
        let done = crate::compat::cpp_try!(self.asm_.new_label());
        let probe = XMM0 + 1;
        crate::compat::cpp_try!(self.asm_.op(
            0,
            false,
            (0x8b, 1),
            RAX as u32,
            &RM::r(RDI),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.alu_ri(4, &RM::r(RAX), 0xfff, 4));
        crate::compat::cpp_try!(self.asm_.alu_ri(7, &RM::r(RAX), 0x1000 - 16, 4));
        crate::compat::cpp_try!(self.asm_.jcc_short(CC_A, call));
        crate::compat::cpp_try!(self.asm_.sse(0x66, 0xef, XMM0, &RM::r(XMM0), false));
        crate::compat::cpp_try!(
            self.asm_
                .sse(0xf3, 0x6f, probe, &RM::m(RDI, 0, kNoReg, 1), false,)
        );
        crate::compat::cpp_try!(self.asm_.sse(0x66, 0x74, probe, &RM::r(XMM0), false));
        crate::compat::cpp_try!(self.asm_.op(
            0x66,
            false,
            (0x0fd7, 2),
            RAX as u32,
            &RM::r(probe),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.op(
            0,
            false,
            (0x85, 1),
            RAX as u32,
            &RM::r(RAX),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.jcc_short(CC_E, call));
        crate::compat::cpp_try!(self.asm_.op(
            0,
            false,
            (0x0fbc, 2),
            RAX as u32,
            &RM::r(RAX),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.jmp_short(done));
        self.asm_.bind(call);
        Ok(done)
    }
    pub(crate) fn resume_terminal(&mut self, function: &Function) -> Result<(), Error> {
        let terminal = self.terminal_;
        self.asm_.bind(terminal);
        let home = self.frame_rm(function.eh.slot);
        crate::compat::cpp_try!(self.asm_.mov_load(RDI, &home, 8, false));
        let begin = self.asm_.size().wrapping_sub(self.base_ as u32);
        self.loop_barrier()?;
        let symbol = self.runtime().unwind_resume;
        crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
        let end = self.asm_.size().wrapping_sub(self.base_ as u32);
        crate::compat::cpp_try!(vector::push(
            &mut self.emitter_.unwind_.calls,
            unwind_facts::CallSite {
                begin,
                end,
                landing: 0,
                args: 0,
            },
        ));
        Ok(())
    }
    pub(crate) fn mov(&mut self, a: &Operand, b: &Operand, keep_flags: bool) -> Result<(), Error> {
        if b.kind == OperandKind::Reg {
            crate::compat::cpp_try!(self.asm_.mov_rr(a.reg, b.reg));
        } else if b.kind == OperandKind::Imm {
            crate::compat::cpp_try!(self.move_imm(a.reg, b.imm, keep_flags));
        } else if b.kind != OperandKind::Symbol {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"unsupported mov form",
                InternalError::kNoLocation,
            ))
            .into());
        } else if b.access == SymbolAccess::PcRelative {
            crate::compat::cpp_try!(self.asm_.i386_address(a.reg, b.symbol, b.disp, kNoLabel));
        } else if self.i386() && b.access == SymbolAccess::Got {
            let got = self.runtime().i386_got;
            crate::compat::cpp_try!(self.asm_.i386_address(a.reg, b.symbol, b.disp, got));
        } else if b.access == SymbolAccess::Direct {
            crate::compat::cpp_try!(self.asm_.lea(a.reg, &RM::rip(b.symbol, b.disp)));
        } else if self.image().target == Target::MacOS && b.access.is_thread_local() {
            crate::compat::cpp_try!(self.asm_.mov_tlv(R11, b.symbol));
            self.loop_barrier()?;
            let symbol = self.runtime().tlv_lookup;
            crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
            crate::compat::cpp_try!(self.asm_.mov_rr(a.reg, R11));
            if b.disp != 0 {
                crate::compat::cpp_try!(self.asm_.lea(a.reg, &RM::m(a.reg, b.disp, kNoReg, 1)));
            }
        } else if b.access == SymbolAccess::TlsLocal {
            crate::compat::cpp_try!(self.asm_.tls_local_exec(a.reg, b.symbol, b.disp));
        } else if b.access == SymbolAccess::TlsDescriptor {
            self.loop_barrier()?;
            self.asm_.tls_descriptor(a.reg, b.symbol)?;
            if b.disp != 0 {
                self.asm_.lea(a.reg, &RM::m(a.reg, b.disp, kNoReg, 1))?;
            }
        } else {
            if b.access == SymbolAccess::Got {
                crate::compat::cpp_try!(self.asm_.mov_got(a.reg, b.symbol));
            } else {
                crate::compat::cpp_try!(self.asm_.tls_initial_exec(a.reg, b.symbol));
            }
            if b.disp != 0 {
                crate::compat::cpp_try!(self.asm_.lea(a.reg, &RM::m(a.reg, b.disp, kNoReg, 1)));
            }
        }
        Ok(())
    }
    pub(crate) fn instruction(
        &mut self,
        function: &Function,
        inst: &Inst,
        index: u32,
        last: bool,
    ) -> Result<(), Error> {
        {
            let a = &inst.ops[0];
            let b = &inst.ops[1];
            match inst.opcode() {
                Op::Asm => {
                    crate::compat::cpp_try!(self.emit_inline_assembly(function, inst, a, b));
                }
                Op::Mov => {
                    // Only a zero has a form that sets the flags.
                    let zero = b.kind == OperandKind::Imm && b.imm == 0;
                    let keep_flags = zero && self.flags_read_after(function, index);
                    crate::compat::cpp_try!(self.mov(a, b, keep_flags));
                }
                Op::Load => {
                    let loc = crate::compat::cpp_try!(self.rm(b));
                    let bytes = self.operand_bytes(inst.r#type);
                    crate::compat::cpp_try!(self.asm_.mov_load(
                        a.reg,
                        &loc,
                        bytes,
                        signed_load(inst.r#type),
                    ));
                }
                Op::Store => crate::compat::cpp_try!(self.store(inst)),
                Op::Lea => {
                    crate::compat::cpp_try!(self.emit_load_address(function, inst, index, a, b));
                }
                op @ (Op::Add | Op::Sub) => {
                    if function.o3_layout
                        && !self.i386()
                        && a.kind == OperandKind::Reg
                        && b.kind == OperandKind::Imm
                        && b.imm == 0
                        && self.operand_bytes(inst.r#type) == 8
                        && !self.flags_read_after(function, index)
                    {
                        // Identity 64-bit add/sub by 0 when flags are dead.
                    } else if b.kind == OperandKind::Imm
                        && (b.imm == 1 || b.imm == -1)
                        && !self.flags_read_after(function, index)
                    {
                        let location = crate::compat::cpp_try!(self.rm(a));
                        let bytes = self.operand_bytes(inst.r#type);
                        crate::compat::cpp_try!(self.asm_.step(
                            &location,
                            (op == Op::Sub) == (b.imm == 1),
                            bytes,
                        ));
                    } else {
                        crate::compat::cpp_try!(self.alu(if op == Op::Add { 0 } else { 5 }, inst));
                    }
                    crate::compat::cpp_try!(self.argument_area(inst));
                }
                Op::Or => {
                    if !(function.o3_layout
                        && !self.i386()
                        && a.kind == OperandKind::Reg
                        && b.kind == OperandKind::Imm
                        && b.imm == 0
                        && self.operand_bytes(inst.r#type) == 8
                        && !self.flags_read_after(function, index))
                    {
                        crate::compat::cpp_try!(self.alu(1, inst));
                    }
                }
                Op::And => crate::compat::cpp_try!(self.alu(4, inst)),
                Op::Xor => {
                    if !(function.o3_layout
                        && !self.i386()
                        && a.kind == OperandKind::Reg
                        && b.kind == OperandKind::Imm
                        && b.imm == 0
                        && self.operand_bytes(inst.r#type) == 8
                        && !self.flags_read_after(function, index))
                    {
                        crate::compat::cpp_try!(self.alu(6, inst));
                    }
                }
                Op::Adc => crate::compat::cpp_try!(self.alu(2, inst)),
                Op::Sbb => crate::compat::cpp_try!(self.alu(3, inst)),
                Op::Cmp => crate::compat::cpp_try!(self.compare(inst)),
                Op::Test | Op::Bt => crate::compat::cpp_try!(self.bit_test(inst)),
                Op::Imul => crate::compat::cpp_try!(self.multiply(inst)),
                Op::Neg | Op::Not => {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.unary(
                        if inst.opcode() == Op::Neg { 3 } else { 2 },
                        &loc,
                        if inst.r#type == TypeKind::I32 || inst.r#type == TypeKind::U32 {
                            4
                        } else {
                            8
                        },
                    ));
                }
                Op::Bswap => {
                    if self.operand_bytes(inst.r#type) == 2 {
                        let loc = crate::compat::cpp_try!(self.rm(a));
                        crate::compat::cpp_try!(self.asm_.shift_ri(0, &loc, 8, 2));
                    } else {
                        let wide = self.operand_bytes(inst.r#type) == 8;
                        crate::compat::cpp_try!(self.asm_.bswap(a.reg, wide));
                    }
                }
                Op::Popcnt => {
                    let loc = crate::compat::cpp_try!(self.rm(b));
                    let wide = self.operand_bytes(inst.r#type) == 8;
                    crate::compat::cpp_try!(self.asm_.op(
                        0xf3,
                        wide,
                        (0x0fb8, 2),
                        a.reg as u32,
                        &loc,
                        (false, 0),
                    ));
                }
                Op::Bsf => {
                    let loc = crate::compat::cpp_try!(self.rm(b));
                    let wide = self.operand_bytes(inst.r#type) == 8;
                    crate::compat::cpp_try!(self.asm_.op(
                        0xf3,
                        wide,
                        (0x0fbc, 2),
                        a.reg as u32,
                        &loc,
                        (false, 0),
                    ));
                }
                Op::Bsr | Op::Cmov => {
                    crate::compat::cpp_try!(self.emit_scan_or_conditional_move(inst, a, b));
                }
                Op::Shl | Op::Shr | Op::Sar | Op::Rol | Op::Ror => {
                    crate::compat::cpp_try!(self.shift(inst))
                }
                Op::Setcc => {
                    crate::compat::cpp_try!(self.asm_.setcc(Cond(inst.sub), a.reg))
                }
                Op::Movzx => crate::compat::cpp_try!(self.asm_.movzx_rr8(a.reg, b.reg)),
                Op::Sext => {
                    let bytes = self.operand_bytes(inst.r#type);
                    crate::compat::cpp_try!(self.asm_.mov_load(
                        a.reg,
                        &RM::r(if inst.nops == 2 { b.reg } else { a.reg }),
                        bytes,
                        true,
                    ));
                }
                Op::Zext => {
                    if inst.r#type == TypeKind::I1 {
                        crate::compat::cpp_try!(self.asm_.alu_ri(4, &RM::r(a.reg), 1, 4));
                    } else {
                        let bytes = self.operand_bytes(inst.r#type);
                        crate::compat::cpp_try!(self.asm_.mov_load(
                            a.reg,
                            &RM::r(if inst.nops == 2 { b.reg } else { a.reg }),
                            bytes,
                            false,
                        ));
                    }
                }
                Op::Cqo => {
                    if self.i386() {
                        crate::compat::cpp_try!(self.asm_.word_prefix());
                    } else if inst.r#type != TypeKind::I32 {
                        crate::compat::cpp_try!(self.asm_.byte(0x48));
                    }
                    crate::compat::cpp_try!(self.asm_.byte(0x99));
                }
                Op::Idiv => {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.unary(
                        7,
                        &loc,
                        if inst.r#type == TypeKind::I32 { 4 } else { 8 },
                    ));
                }
                Op::Div => {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.unary(
                        6,
                        &loc,
                        if inst.r#type == TypeKind::I32 { 4 } else { 8 },
                    ));
                }
                Op::MulWide => {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.unary(4, &loc, 8));
                }
                Op::ImulWide => {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.unary(5, &loc, 8));
                }
                Op::Jcc => {
                    let label = self.emitter_.labels_.get(a.symbol as usize).copied().must();
                    crate::compat::cpp_try!(self.branch(Cond(inst.sub), true, label))
                }
                Op::Jmp => {
                    let label = self.emitter_.labels_.get(a.symbol as usize).copied().must();
                    crate::compat::cpp_try!(self.branch(CC_O, false, label))
                }
                Op::IndirectJump => {
                    let target = crate::compat::cpp_try!(self.rm(a));
                    self.indirect_transfer(&target, false, false)?;
                }
                Op::JumpTable => crate::compat::cpp_try!(self.jump_table(inst)),
                Op::Nop => {}
                Op::Call | Op::TailJump => {
                    if inst.opcode() == Op::Call {
                        crate::compat::cpp_try!(self.call(inst));
                    } else {
                        crate::compat::cpp_try!(self.tail_jump(function, inst));
                    }
                }
                Op::CopyBytes => crate::compat::cpp_try!(self.copy_bytes(inst)),
                Op::ZeroBytes => crate::compat::cpp_try!(self.zero_bytes(inst)),
                Op::Ret => crate::compat::cpp_try!(self.ret(function, inst, last)),
                Op::Prologue => crate::compat::cpp_try!(self.prologue(function)),
                Op::FRet => {
                    crate::compat::cpp_try!(self.emit_float_return(function, inst, last, a, b));
                }
                Op::FStp => crate::compat::cpp_try!(self.x87_result(inst)),
                Op::FMov => crate::compat::cpp_try!(self.float_move(inst)),
                Op::Vector => crate::compat::cpp_try!(self.vector_op(inst)),
                Op::FAdd | Op::FSub | Op::FMul | Op::FDiv | Op::FNeg | Op::FAbs => {
                    crate::compat::cpp_try!(self.float_arith(inst))
                }
                Op::FCmp => crate::compat::cpp_try!(self.float_compare(a, b, inst.r#type, false)),
                Op::FSetcc => crate::compat::cpp_try!(self.float_setcc(inst)),
                Op::Convert => crate::compat::cpp_try!(self.convert(inst)),
                Op::Wide => crate::compat::cpp_try!(self.wide(inst)),
                Op::WideSetcc | Op::WideCmpBranch => {
                    crate::compat::cpp_try!(self.wide_compare(inst))
                }
                Op::LockXadd | Op::Xchg | Op::LockCmpxchg => {
                    crate::compat::cpp_try!(self.emit_atomic_exchange(inst, a, b));
                }
                Op::LockCmpxchg16b => crate::compat::cpp_try!(self.cmpxchg16b(inst)),
                Op::LockAdd => {
                    crate::compat::cpp_try!(self.emit_atomic_arithmetic(inst, a, b));
                }
                Op::Mfence => {
                    crate::compat::cpp_try!(self.asm_.byte(0x0f));
                    crate::compat::cpp_try!(self.asm_.byte(0xae));
                    crate::compat::cpp_try!(self.asm_.byte(0xf0));
                }
                Op::VaStart => {
                    crate::compat::cpp_try!(self.emit_va_start(inst, a, b));
                }
                Op::VaArg => crate::compat::cpp_try!(self.variadic_argument(inst)),
                op @ (Op::ReadMxcsr | Op::WriteMxcsr) => {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.sse(
                        0,
                        0xae,
                        if op == Op::ReadMxcsr { 3 } else { 2 },
                        &loc,
                        false,
                    ));
                }
                Op::StackSave => {
                    crate::compat::cpp_try!(self.asm_.mov_store(&RM::r(a.reg), RSP, 8))
                }
                Op::StackRestore => {
                    crate::compat::cpp_try!(self.asm_.mov_store(&RM::r(RSP), a.reg, 8))
                }
                Op::StackAlloc => {
                    crate::compat::cpp_try!(self.emit_stack_alloc(inst, a, b));
                }
                Op::EhPush
                | Op::EhPop
                | Op::Throw
                | Op::Resume
                | Op::LoadException
                | Op::EhMark
                | Op::EhCatch
                | Op::LoadSelector
                | Op::Landing
                | Op::EhSelect
                | Op::CatchAll => crate::compat::cpp_try!(self.eh(inst)),
                Op::Trap => {
                    crate::compat::cpp_try!(self.asm_.byte(0x0f));
                    crate::compat::cpp_try!(self.asm_.byte(0x0b));
                }
                _ => {
                    return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                        c"unsupported machine instruction",
                        InternalError::kNoLocation,
                    ))
                    .into());
                }
            }
            Ok(())
        }
    }

    fn emit_scan_or_conditional_move(
        &mut self,
        inst: &Inst,
        a: &Operand,
        b: &Operand,
    ) -> Result<(), Error> {
        let loc = crate::compat::cpp_try!(self.rm(b));
        let opcode = if inst.opcode() == Op::Bsr {
            0x0fbd
        } else {
            0x0f40u32 + (inst.sub as u32 & 15)
        };
        let wide = inst.opcode() == Op::Cmov || self.operand_bytes(inst.r#type) == 8;
        crate::compat::cpp_try!(
            self.asm_
                .op(0, wide, (opcode, 2), a.reg as u32, &loc, (false, 0),)
        );

        Ok(())
    }

    fn emit_stack_alloc(&mut self, inst: &Inst, a: &Operand, b: &Operand) -> Result<(), Error> {
        if b.kind == OperandKind::Imm {
            crate::compat::cpp_try!(self.asm_.alu_ri(
                5,
                &RM::r(RSP),
                crate::compat::cpp_try!(narrowed(b.imm.wrapping_add(15) & !15i64, 8)),
                8,
            ));
        } else {
            let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
            crate::compat::cpp_try!(self.asm_.mov_rr(s, b.reg));
            crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(s), 15, 8));
            crate::compat::cpp_try!(self.asm_.alu_ri(4, &RM::r(s), -16, 8));
            crate::compat::cpp_try!(self.asm_.alu_rr(5, RSP, &RM::r(s), 8));
        }
        crate::compat::cpp_try!(self.asm_.mov_store(&RM::r(a.reg), RSP, 8));

        Ok(())
    }

    fn emit_va_start(&mut self, inst: &Inst, a: &Operand, b: &Operand) -> Result<(), Error> {
        let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
        let list = crate::compat::cpp_try!(self.rm(a));
        crate::compat::cpp_try!(
            self.asm_
                .mov_store_imm(&list, (inst.aux & 0xffff) as i64, 4,)
        );
        crate::compat::cpp_try!(self.asm_.mov_store_imm(
            &list.displaced(4),
            (inst.aux >> 16) as i64,
            4,
        ));
        let home = self.frame_rm(inst.aux2 as i32);
        crate::compat::cpp_try!(self.asm_.lea(s, &home));
        crate::compat::cpp_try!(self.asm_.mov_store(&list.displaced(8), s, 8));
        let loc = crate::compat::cpp_try!(self.rm(b));
        crate::compat::cpp_try!(self.asm_.lea(s, &loc));
        crate::compat::cpp_try!(self.asm_.mov_store(&list.displaced(16), s, 8,));

        Ok(())
    }

    fn emit_float_return(
        &mut self,
        function: &Function,
        inst: &Inst,
        last: bool,
        a: &Operand,
        b: &Operand,
    ) -> Result<(), Error> {
        if !self.relax_pass_ {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().returns = self.stats().returns.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().returns.pre_increment();
            }
        }
        if inst.nops == 2 {
            crate::compat::cpp_try!(self.x87_load(b, TypeKind::F80));
        }
        crate::compat::cpp_try!(self.x87_load(a, TypeKind::F80));
        crate::compat::cpp_try!(self.return_jump(function, last));

        Ok(())
    }

    fn emit_atomic_arithmetic(
        &mut self,
        inst: &Inst,
        a: &Operand,
        b: &Operand,
    ) -> Result<(), Error> {
        if b.kind == OperandKind::Imm && self.operand_bytes(inst.r#type) == 8 && !fits_i32(b.imm) {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"lock_add immediate needs a register",
                InternalError::kNoLocation
            ))
            .into());
        }
        crate::compat::cpp_try!(self.asm_.byte(0xf0));
        if b.kind == OperandKind::Imm && (b.imm == 1 || b.imm == -1) {
            let loc = crate::compat::cpp_try!(self.rm(a));
            let bytes = self.operand_bytes(inst.r#type);
            crate::compat::cpp_try!(self.asm_.step(&loc, b.imm == -1, bytes));
        } else {
            crate::compat::cpp_try!(self.alu(0, inst));
        }

        Ok(())
    }

    fn emit_atomic_exchange(&mut self, inst: &Inst, a: &Operand, b: &Operand) -> Result<(), Error> {
        let w = self.operand_bytes(inst.r#type);
        if inst.opcode() != Op::Xchg {
            crate::compat::cpp_try!(self.asm_.byte(0xf0));
        }
        let opcode = if inst.opcode() == Op::Xchg {
            if w == 1 { 0x86 } else { 0x87 }
        } else if inst.opcode() == Op::LockXadd {
            if w == 1 { 0x0fc0 } else { 0x0fc1 }
        } else {
            if w == 1 { 0x0fb0 } else { 0x0fb1 }
        };
        let loc = crate::compat::cpp_try!(self.rm(a));
        crate::compat::cpp_try!(self.asm_.op(
            if w == 2 { 0x66 } else { 0 },
            w == 8,
            (opcode, if opcode > 0xff { 2 } else { 1 }),
            b.reg as u32,
            &loc,
            (w == 1, 0),
        ));

        Ok(())
    }

    fn emit_load_address(
        &mut self,
        function: &Function,
        inst: &Inst,
        index: u32,
        a: &Operand,
        b: &Operand,
    ) -> Result<(), Error> {
        let mut address = crate::compat::cpp_try!(self.rm(b));
        if (address.base == RBP || address.base == R13)
            && address.disp == 0
            && address.scale == 1
            && address.index != kNoReg
            && address.index != RSP
            && address.index != RBP
            && address.index != R13
            && address.symbol == u32::MAX
            && address.label == u32::MAX
        {
            std::mem::swap(&mut address.base, &mut address.index);
        }
        if address.base == a.reg
            && address.index == kNoReg
            && (address.disp == 1 || address.disp == -1)
            && address.symbol == u32::MAX
            && address.label == u32::MAX
            && !self.flags_read_after(function, index)
        {
            crate::compat::cpp_try!(self.asm_.step(
                &RM::r(a.reg),
                address.disp == -1,
                if inst.r#type == TypeKind::I32 { 4 } else { 8 },
            ));
        } else if inst.r#type == TypeKind::I32 {
            crate::compat::cpp_try!(self.asm_.op(
                0,
                false,
                (0x8d, 1),
                a.reg as u32,
                &address,
                (false, 0),
            ));
        } else {
            crate::compat::cpp_try!(self.asm_.lea(a.reg, &address));
        }

        Ok(())
    }

    fn emit_inline_assembly(
        &mut self,
        function: &Function,
        inst: &Inst,
        a: &Operand,
        b: &Operand,
    ) -> Result<(), Error> {
        crate::compat::cpp_try!(self.loop_barrier());
        let assembly = function.assembly.get().must();
        let plan = assembly
            .plans
            .get(a.imm as u32 as usize)
            .and_then(|p| p.get())
            .must();
        if plan.transfer_bytes != 0 {
            if plan.transfer_register.bank == RegisterBank::Mask {
                let memory = crate::compat::cpp_try!(self.rm(b));
                crate::compat::cpp_try!(self.asm_.with_target(|asm| {
                    encode_assembly_mask_transfer(
                        asm,
                        &plan.transfer_register,
                        &memory,
                        plan.transfer_store,
                        u32::from(plan.transfer_bytes),
                    )
                }));
            } else {
                let memory = crate::compat::cpp_try!(self.rm(b));
                crate::compat::cpp_try!(self.asm_.with_target(|asm| {
                    encode_assembly_vector_transfer(
                        asm,
                        &plan.transfer_register,
                        &memory,
                        plan.transfer_store,
                        u32::from(plan.transfer_bytes),
                    )
                }));
            }
        } else if let Some(module) = &plan.module {
            let text = module.main();
            let padding = 0u32.wrapping_sub(self.asm_.size()) & (text.align - 1) as u32;
            crate::compat::cpp_try!(self.asm_.nops(padding));
            let position = crate::compat::cpp_try!(self.asm_.new_label());
            self.asm_.bind(position);
            let start = self.asm_.size();
            crate::compat::cpp_try!(vector::insert_copy(self.asm_.code(), &text.bytes));
            let offset = start.wrapping_sub(self.base_ as u32);
            let positions = &plan.module_instruction_positions;
            for call in &plan.unwind_calls {
                let &[begin_off, end_off] = positions
                    .get(call.instruction as usize..)
                    .and_then(|s| s.first_chunk::<2>())
                    .must();
                crate::compat::cpp_try!(vector::push(
                    &mut self.unwind_.calls,
                    unwind_facts::CallSite {
                        begin: offset.wrapping_add(begin_off),
                        end: offset.wrapping_add(end_off),
                        landing: inst.eh,
                        args: call.stack,
                    },
                ));
            }
            let mut site = InlineModuleLocation {
                module: Some(module.clone()),
                offset: position,
                exit_offsets: Vec::new(),
            };
            if !plan.instructions.is_empty() {
                let mut offsets = Vec::new();
                let exit_frame = crate::compat::cpp_try!(self.rm(b));
                crate::compat::cpp_try!(self.generated_assembly(
                    plan,
                    &exit_frame,
                    Some(&mut offsets),
                ));
                for &exit in &plan.module_exit_targets {
                    crate::compat::cpp_try!(vector::push(
                        &mut site.exit_offsets,
                        offsets
                            .get(exit as usize)
                            .copied()
                            .must()
                            .wrapping_sub(start),
                    ));
                }
            }
            crate::compat::cpp_try!(vector::push(&mut self.inline_modules_, site));
        } else if plan.unwind_calls.is_empty() {
            let exit_frame = if inst.nops == 2 {
                crate::compat::cpp_try!(self.rm(b))
            } else {
                RM::default()
            };
            crate::compat::cpp_try!(self.generated_assembly(plan, &exit_frame, None));
        } else {
            let mut positions = Vec::new();
            crate::compat::cpp_try!(self.generated_assembly(
                plan,
                &RM::default(),
                Some(&mut positions)
            ));
            crate::compat::cpp_try!(vector::push(&mut positions, self.asm_.size()));
            let base = self.base_ as u32;
            for call in &plan.unwind_calls {
                let &[begin_pos, end_pos] = positions
                    .get(call.instruction as usize..)
                    .and_then(|s| s.first_chunk::<2>())
                    .must();
                crate::compat::cpp_try!(vector::push(
                    &mut self.unwind_.calls,
                    unwind_facts::CallSite {
                        begin: begin_pos.wrapping_sub(base),
                        end: end_pos.wrapping_sub(base),
                        landing: inst.eh,
                        args: call.stack,
                    },
                ));
            }
        }

        Ok(())
    }
    pub(crate) fn store(&mut self, inst: &Inst) -> Result<(), Error> {
        let dst = &inst.ops[0];
        let src = &inst.ops[1];
        let w = self.operand_bytes(inst.r#type);
        if src.kind == OperandKind::Reg {
            let loc = crate::compat::cpp_try!(self.rm(dst));
            crate::compat::cpp_try!(self.asm_.mov_store(&loc, src.reg, w));
            return Ok(());
        }
        if w < 8 || fits_i32(src.imm) {
            // The pinned C++ host evaluates narrowed before rm in this call.
            let value = crate::compat::cpp_try!(narrowed(src.imm, w));
            let loc = crate::compat::cpp_try!(self.rm(dst));
            crate::compat::cpp_try!(self.asm_.mov_store_imm(&loc, value, w));
            return Ok(());
        }
        let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
        crate::compat::cpp_try!(self.load_scratch_imm(s, src.imm));
        let loc = crate::compat::cpp_try!(self.rm(dst));
        crate::compat::cpp_try!(self.asm_.mov_store(&loc, s, 8));
        Ok(())
    }
    pub(crate) fn alu(&mut self, digit: u32, inst: &Inst) -> Result<(), Error> {
        let dst = &inst.ops[0];
        let src = &inst.ops[1];
        let w = self.operand_bytes(inst.r#type);
        if src.kind == OperandKind::Imm {
            if digit == 4
                && w == 8
                && src.imm >= 0
                && src.imm <= 0xffff_ffff
                && dst.kind == OperandKind::Reg
            {
                let loc = crate::compat::cpp_try!(self.rm(dst));
                crate::compat::cpp_try!(self.asm_.alu_ri(4, &loc, src.imm, 4));
                return Ok(());
            }
            if w < 8 || fits_i32(src.imm) {
                // The pinned C++ host evaluates narrowed before rm in this call.
                let value = crate::compat::cpp_try!(narrowed(src.imm, w));
                let loc = crate::compat::cpp_try!(self.rm(dst));
                crate::compat::cpp_try!(self.asm_.alu_ri(digit, &loc, value, w));
                return Ok(());
            }
            let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
            crate::compat::cpp_try!(self.load_scratch_imm(s, src.imm));
            if dst.kind == OperandKind::Reg {
                crate::compat::cpp_try!(self.asm_.alu_rr(digit, dst.reg, &RM::r(s), w,));
            } else {
                let loc = crate::compat::cpp_try!(self.rm(dst));
                crate::compat::cpp_try!(self.asm_.alu_mr(digit, &loc, s, w));
            }
            return Ok(());
        }
        if dst.kind == OperandKind::Reg {
            let loc = crate::compat::cpp_try!(self.rm(src));
            crate::compat::cpp_try!(self.asm_.alu_rr(digit, dst.reg, &loc, w));
        } else {
            let loc = crate::compat::cpp_try!(self.rm(dst));
            crate::compat::cpp_try!(self.asm_.alu_mr(digit, &loc, src.reg, w));
        }
        Ok(())
    }
    pub(crate) fn bit_test(&mut self, inst: &Inst) -> Result<(), Error> {
        {
            let a = &inst.ops[0];
            let b = &inst.ops[1];
            let low_mask = inst.opcode() == Op::Test
                && b.kind == OperandKind::Imm
                && b.imm >= 0
                && b.imm <= i32::MAX as i64;
            let w = if low_mask && self.operand_bytes(inst.r#type) == 8 {
                4
            } else {
                self.operand_bytes(inst.r#type)
            };
            let prefix = if w == 2 { 0x66 } else { 0 };
            if inst.opcode() == Op::Bt {
                if b.kind == OperandKind::Imm {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.op(
                        prefix,
                        w == 8,
                        (0x0fba, 2),
                        4,
                        &loc,
                        (false, 1),
                    ));
                    crate::compat::cpp_try!(self.asm_.imm(b.imm & (w * 8 - 1) as i64, 1));
                } else {
                    let loc = crate::compat::cpp_try!(self.rm(a));
                    crate::compat::cpp_try!(self.asm_.op(
                        prefix,
                        w == 8,
                        (0x0fa3, 2),
                        b.reg as u32,
                        &loc,
                        (false, 0),
                    ));
                }
                return Ok(());
            }
            if b.kind == OperandKind::Reg {
                let loc = crate::compat::cpp_try!(self.rm(a));
                crate::compat::cpp_try!(self.asm_.test_rr(&loc, b.reg, w));
                return Ok(());
            }
            if w < 8 || fits_i32(b.imm) {
                let value = crate::compat::cpp_try!(narrowed(b.imm, w));
                let loc = crate::compat::cpp_try!(self.rm(a));
                crate::compat::cpp_try!(self.asm_.test_ri(&loc, value, w));
                return Ok(());
            }
            let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
            crate::compat::cpp_try!(self.load_scratch_imm(s, b.imm));
            let loc = crate::compat::cpp_try!(self.rm(a));
            crate::compat::cpp_try!(self.asm_.op(
                prefix,
                true,
                (0x85, 1),
                s as u32,
                &loc,
                (false, 0)
            ));
            Ok(())
        }
    }
    pub(crate) fn compare(&mut self, inst: &Inst) -> Result<(), Error> {
        let a = &inst.ops[0];
        let b = &inst.ops[1];
        let w = self.operand_bytes(inst.r#type);
        if b.kind == OperandKind::Imm {
            if b.imm == 0 && a.kind == OperandKind::Reg {
                crate::compat::cpp_try!(self.asm_.test_rr(&RM::r(a.reg), a.reg, w));
                return Ok(());
            }
            if w < 8 || fits_i32(b.imm) {
                // Preserve the pinned host's narrowing demand before rm.
                let value = crate::compat::cpp_try!(narrowed(b.imm, w));
                let loc = crate::compat::cpp_try!(self.rm(a));
                crate::compat::cpp_try!(self.asm_.alu_ri(7, &loc, value, w));
                return Ok(());
            }
            let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
            crate::compat::cpp_try!(self.load_scratch_imm(s, b.imm));
            if a.kind == OperandKind::Reg {
                crate::compat::cpp_try!(self.asm_.alu_rr(7, a.reg, &RM::r(s), w));
            } else {
                let loc = crate::compat::cpp_try!(self.rm(a));
                crate::compat::cpp_try!(self.asm_.alu_mr(7, &loc, s, w));
            }
            return Ok(());
        }
        if a.kind == OperandKind::Reg {
            let loc = crate::compat::cpp_try!(self.rm(b));
            crate::compat::cpp_try!(self.asm_.alu_rr(7, a.reg, &loc, w));
        } else {
            let loc = crate::compat::cpp_try!(self.rm(a));
            crate::compat::cpp_try!(self.asm_.alu_mr(7, &loc, b.reg, w));
        }
        Ok(())
    }
    pub(crate) fn multiply(&mut self, inst: &Inst) -> Result<(), Error> {
        let dst = inst.ops[0].reg;
        let src = &inst.ops[1];
        let w = self.operand_bytes(inst.r#type);
        if inst.nops == 3 {
            // Preserve the pinned host's narrowing demand before rm.
            let value = crate::compat::cpp_try!(narrowed(inst.ops[2].imm, w)) as i32;
            let loc = crate::compat::cpp_try!(self.rm(src));
            crate::compat::cpp_try!(self.asm_.imul_rri(dst, &loc, value, w));
            return Ok(());
        }
        if src.kind != OperandKind::Imm {
            let loc = crate::compat::cpp_try!(self.rm(src));
            crate::compat::cpp_try!(self.asm_.imul_rr(dst, &loc, w));
            return Ok(());
        }
        let v = src.imm;
        if v > 0 && w == 8 {
            let mut shift = 0;
            let mut odd = v;
            while odd & 1 == 0 {
                odd >>= 1;
                shift += 1;
            }
            if odd == 1 || odd == 3 || odd == 5 || odd == 9 {
                if odd != 1 {
                    crate::compat::cpp_try!(
                        self.asm_.lea(dst, &RM::m(dst, 0, dst, (odd - 1) as u8))
                    );
                }
                if shift != 0 {
                    crate::compat::cpp_try!(self.asm_.shift_ri(4, &RM::r(dst), shift, 8,));
                }
                return Ok(());
            }
        }
        if v > 1 && w == 4 && (v & (v - 1)) == 0 && v < 1i64 << 32 {
            crate::compat::cpp_try!(self.asm_.shift_ri(
                4,
                &RM::r(dst),
                (v as u64).trailing_zeros(),
                4,
            ));
            return Ok(());
        }
        crate::compat::cpp_try!(self.asm_.imul_rri(
            dst,
            &RM::r(dst),
            crate::compat::cpp_try!(narrowed(v, w)) as i32,
            w,
        ));
        Ok(())
    }
}
