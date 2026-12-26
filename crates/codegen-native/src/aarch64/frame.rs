//! Frame storage and scalar access.
use super::aarch64_abi_h::{Argument, Arguments, Bank, classify, memory_value};
use super::aarch64_error_h::AArch64Error;
use super::aarch64_logical_immediate_h::logical_immediate;
use super::aarch64_mir_h::{Fixup, FrameRule, Function, Op};
use super::aarch64_selector_h::Selector;
use super::aarch64_words::Words;
use super::allocation_cpp::Error;
use super::function_ir_h::escaped_slots;
use super::ir_symbol_model_h::{CAM_VARIADIC, GSM_THREAD_LOCAL, SBM_WEAK};
use super::lowir_instruction_h::{SymbolId, TempId, Value, kNoId, kTailCall};
use super::lowir_literals_h::integer_as_float;
use super::lowir_program_h::{Program, SymbolKind};
use super::lowir_types_h::{
    Opcode, Type, TypeKind, ValueKind, data_alignment, integer_bits, storage_bytes,
};
use super::machine_frame_lifetimes_h::{returned_object_slot, sequential_copy_slots};
use super::native_asm_constraints_h::kAArch64BindingRegisters;
use super::native_asm_environment_h::AssemblyEnvironment;
use super::target_model_h::is_darwin;
use crate::compat::indexed::IndexSpace;
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

impl<'a> Selector<'a> {
    pub fn new(
        program: &'a Program,
        symbol: SymbolId,
        out: &'a mut Function,
        (level, pic): (i32, bool),
        leaf_registers: &'a [u32],
        InstructionOptions {
            minimize_size,
            contract_float,
            fixed_x18,
            general_regs_only,
            loaded,
            movable,
        }: InstructionOptions,
        (assembly, assembly_identity): (Option<&'a mut AssemblyEnvironment>, u32),
    ) -> Self {
        let definition = &program.functions[program.symbols[symbol as usize].detail as usize];
        let body = definition
            .body
            .get()
            .expect("a selected definition has a body");
        let signature = &program.signatures[definition.signature as usize];
        Self {
            program_: program,
            symbol_: symbol,
            body_: body,
            signature_: signature,
            out_: out,
            level_: level,
            pic_: pic,
            minimize_size_: minimize_size,
            contract_float_: contract_float,
            free_x18_: !fixed_x18 && !is_darwin(program.target),
            general_regs_only_: general_regs_only,
            loaded_: loaded,
            movable_: movable,
            has_fused_multiply_add_: false,
            assembly_unavailable_: 0,
            assembly_: assembly,
            assembly_identity_: assembly_identity,
            leaf_registers_: leaf_registers,
            named_: Arguments::new(is_darwin(program.target)),
            variadic_area_: kNoId,
            frame_pointer_: kNoId,
            tls_vectors_: kNoId,
            frame_code_: Default::default(),
            result_: Argument {
                bank: Bank::General,
                first: 0,
                pieces: 0,
                piece_bytes: 0,
                indirect: false,
            },
            call_indices_: Vec::new(),
            calls_: Vec::new(),
            assembly_pads_: Vec::new(),
            selectors_: Vec::new(),
            exception_slot_: kNoId,
            dynamic_stack_: false,
            stack_pair_: false,
            outgoing_: 0,
            fallthrough_: kNoId,
            slots_: Vec::new(),
            homes_: Vec::new(),
            registers_: Vec::new(),
            vectors_: Vec::new(),
            call_result_slots_: Vec::new(),
            uses_: Vec::new(),
            unused_: Vec::new(),
            words_: Words::default(),
            preserved_: Vec::new(),
            preserved_fp_: Vec::new(),
            phis_: Default::default(),
            entry_regs_: Vec::new(),
            aliases_: Vec::new(),
            loose_: Vec::new(),
            spill_homes_: Vec::new(),
            increments_: Vec::new(),
            entry_elided_: Vec::new(),
            bit_tests_: Vec::new(),
            argument_spills_: Vec::new(),
            simd_call_spills_: Vec::new(),
            remat_slots_: Vec::new(),
            entry_moves_: Vec::new(),
            exit_moves_: Vec::new(),
            exit_done_: kNoId,
            deferred_edges_: Vec::new(),
            forwarded_: Vec::new(),
            frame_phi_blocks_: Vec::new(),
            snapshot_edges_: Vec::new(),
            phi_area_: 0,
            held_constants_: Vec::new(),
            held_divisions_: Vec::new(),
            word_accesses_: Vec::new(),
            parameter_words_: Vec::new(),
            object_words_: Vec::new(),
            frame_: 0,
            result_slot_: kNoId,
            result_reg_: kNoId,
            slot_mentions_: Vec::new(),
            result_pointer_: kNoId,
            block_frequency_: Vec::new(),
            branch_estimates_: Vec::new(),
            block_weights_: Vec::new(),
        }
    }

    pub(super) fn reserve(&mut self, mut size: u64, mut alignment: u32) -> Result<u32, Error> {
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
        let start = (u64::from(self.frame_) + u64::from(alignment)).wrapping_sub(1)
            & !u64::from(alignment.wrapping_sub(1));
        if start.wrapping_add(size) > i32::MAX as u64 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"AArch64 stack frame exceeds 2 GiB",
            )?)?
            .into());
        }
        self.frame_ = start.wrapping_add(size) as u32;
        Ok(start as u32)
    }

    pub(super) fn plan_slots(&mut self) -> Result<(), Error> {
        let owners = if self.level_ != 0 {
            sequential_copy_slots(self.program_, self.body_)?
        } else {
            Vec::new()
        };
        for (i, body_slot) in self.body_.slots.iter().enumerate() {
            let r#type = body_slot.r#type;
            let slot = if i as u32 == self.result_slot_ {
                kNoId
            } else if let Some(&owner) = owners.get(i)
                && (owner as usize) < i
                && owner != self.result_slot_
                && let Some(&reused) = self.slots_.get(owner as usize)
            {
                reused
            } else {
                self.reserve(
                    storage_bytes(r#type).wrapping_add(7) & !7,
                    data_alignment(r#type),
                )?
            };
            vector::push(&mut self.slots_, slot)?;
        }
        Ok(())
    }

    pub fn plan(&mut self) -> Result<(), Error> {
        if self.level_ != 0 {
            self.words_ = Words::find(self.body_)?;
        }
        vector::resize(&mut self.out_.labels, self.body_.blocks.len(), kNoId)?;
        let mut outgoing = 0;
        let mut has_phi = false;
        self.result_ = classify(
            self.signature_.result,
            self.signature_.boundary.result_shape,
        )?;
        let darwin = self.named_.darwin;
        let symbols = &self.program_.symbols;
        let tls_access = |v: Value| {
            darwin
                && v.is(ValueKind::Symbol)
                && symbols
                    .get(v.index as usize)
                    .is_some_and(|s| s.metadata.facts.storage == GSM_THREAD_LOCAL)
        };
        let tls_for = symbols
            .get(self.symbol_ as usize)
            .map_or(kNoId, |s| s.metadata.tls_for);
        let mut calls = self.named_.darwin && self.body_.operands.iter().copied().any(tls_access);
        let mut starts_variadic = false;
        let mut eh = false;
        let mut tail_safe =
            self.level_ >= 2 && self.signature_.boundary.arity != CAM_VARIADIC && tls_for == kNoId;
        let mut has_tail = false;
        let mut asm_clobbers = 0u64;
        let body = self.body_;
        IndexSpace::with2(
            body.blocks.len(),
            body.instructions.len(),
            |blks, insts| -> Result<(), Error> {
                let body_blocks = blks.slice(&body.blocks);
                let body_insts = insts.slice(&body.instructions);
                for &block_raw in &body.layout {
                    let Some(block) = blks.get(block_raw) else {
                        continue;
                    };
                    let mut i = body_blocks[block].first;
                    while let Some(ii) = insts.next_link(i) {
                        let inst = &body_insts[ii];
                        if self.named_.darwin && !calls {
                            for &operand in &inst.ops {
                                calls |= tls_access(operand);
                            }
                        }
                        if inst.op == Opcode::Asm {
                            asm_clobbers |= self.assembly_clobbers(inst, true)?;
                            self.assembly_unavailable_ = kAArch64BindingRegisters;
                        }
                        tail_safe &= inst.op != Opcode::Asm
                            && !(inst.op == Opcode::Addr && !inst.ops[0].is(ValueKind::Symbol));
                        self.dynamic_stack_ |= inst.op == Opcode::StackSave
                            || inst.op == Opcode::StackAlloc
                            || inst.op == Opcode::StackRestore;
                        if inst.op == Opcode::FrameAddress {
                            self.frame_pointer_ = 0;
                        }
                        starts_variadic |= inst.op == Opcode::VaStart;
                        eh |= (inst.op >= Opcode::EhTry && inst.op <= Opcode::Resume)
                            || inst.op == Opcode::Exception
                            || inst.op == Opcode::ExceptionSelector;
                        calls |= inst.op == Opcode::Resume;
                        has_phi |= inst.op == Opcode::Phi;
                        self.has_fused_multiply_add_ |= inst.op == Opcode::FusedMultiplyAdd;
                        if inst.op == Opcode::Call {
                            if self.call_indices_.is_empty() {
                                vector::resize(&mut self.call_indices_, insts.len(), kNoId)?;
                            }
                            if let Some(slot) = self.call_indices_.get_mut(ii.usize()) {
                                *slot = self.calls_.len() as u32;
                            }
                            let mut layout = self.call_layout(inst)?;
                            layout.block = block_raw;
                            if !self.leaf_registers_.is_empty() && inst.ops[0].is(ValueKind::Symbol)
                            {
                                layout.preserved_callers = self
                                    .leaf_registers_
                                    .get(inst.ops[0].index as usize)
                                    .copied()
                                    .unwrap_or(0);
                                if layout.preserved_callers != 0 {
                                    for arg in &layout.args {
                                        if arg.bank == Bank::General {
                                            layout.preserved_callers &=
                                                !(((1u32 << arg.pieces) - 1) << arg.first);
                                        }
                                    }
                                }
                            }
                            let required = inst.sub == kTailCall;
                            let tail = required
                                || (tail_safe
                                    && layout.convert.is_none()
                                    && self.tail_compatible(inst, &layout));
                            layout.tail = tail;
                            has_tail |= tail && !required;
                            calls |= !tail;
                            outgoing = outgoing.max(layout.size);
                            vector::push(&mut self.calls_, layout)?;
                        }
                        i = inst.next;
                    }
                }
                Ok(())
            },
        )?;
        self.assembly_unavailable_ |= asm_clobbers;
        calls |= asm_clobbers & (1u64 << 30) != 0;
        if self.frame_pointer_ != kNoId && asm_clobbers & (1u64 << 29) != 0 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"assembly clobbers the frame pointer",
            )?)?
            .into());
        }
        if self.dynamic_stack_ && asm_clobbers & (1u64 << 28) != 0 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"assembly clobbers the dynamic frame base",
            )?)?
            .into());
        }
        if has_tail && tail_safe && !self.body_.slots.is_empty() {
            let escaped = escaped_slots(self.body_, true)?;
            tail_safe = !escaped.iter().any(|&used| used != 0);
        }
        if has_tail
            && (!tail_safe
                || eh
                || starts_variadic
                || self.dynamic_stack_
                || self.frame_pointer_ != kNoId)
        {
            for (inst, &index) in self.body_.instructions.iter().zip(&self.call_indices_) {
                if index != kNoId
                    && inst.sub != kTailCall
                    && let Some(call) = self.calls_.get_mut(index as usize)
                {
                    call.tail = false;
                }
            }
            calls = true;
        }
        self.outgoing_ = outgoing.wrapping_add(15) & !15;
        self.reserve(u64::from(self.outgoing_), 16)?;
        if eh {
            self.prepare_exceptions()?;
        }
        if starts_variadic && !self.named_.darwin {
            self.variadic_area_ = self.reserve(
                if self.general_regs_only_ {
                    64
                } else {
                    64 + 128
                },
                16,
            )?;
        }
        if self.result_.indirect {
            if self.level_ == 0 || calls || self.assembly_unavailable_ != 0 {
                self.result_pointer_ = self.reserve(8, 8)?;
            }
            if self.level_ != 0 && !eh && !self.body_.slots.is_empty() {
                let slot = returned_object_slot(self.body_, self.signature_.result, &[])?;
                if let Some(s) = self.body_.slots.get(slot as usize)
                    && s.r#type == self.signature_.result
                    && escaped_slots(self.body_, true)?.get(slot as usize).copied() == Some(0)
                {
                    self.result_slot_ = slot;
                }
            }
        }
        if calls || self.dynamic_stack_ || self.frame_pointer_ != kNoId {
            if self.named_.darwin || self.frame_pointer_ != kNoId {
                self.frame_pointer_ = self.reserve(8, 16)?;
                vector::push(&mut self.preserved_, (29, self.frame_pointer_))?;
            }
            let offset = self.reserve(8, 8)?;
            vector::push(&mut self.preserved_, (30, offset))?;
        }
        for reg in 19..=29 {
            if asm_clobbers & (1u64 << reg) != 0 {
                let offset = self.reserve(8, 8)?;
                vector::push(&mut self.preserved_, (reg, offset))?;
            }
        }
        for reg in 8..=15 {
            if asm_clobbers & (1u64 << (32 + reg)) != 0 {
                let offset = self.reserve(8, 8)?;
                vector::push(&mut self.preserved_fp_, (reg, offset))?;
            }
        }
        self.allocate()?;
        if self.level_ >= 2
            && self.result_pointer_ != kNoId
            && !eh
            && !self.dynamic_stack_
            && tls_for == kNoId
        {
            let mut used = 0u32;
            for &(reg, _) in &self.preserved_ {
                used |= 1u32 << reg;
            }
            let available = (0x3ff << 19) & !used;
            if available != 0 {
                self.result_reg_ = available.trailing_zeros();
                vector::reserve_one(&mut self.preserved_)?;
                self.preserved_
                    .insert(0, (self.result_reg_, self.result_pointer_));
            }
        }
        if self.named_.darwin && tls_for != kNoId {
            for reg in [1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14] {
                let offset = self.reserve(8, 8)?;
                vector::push(&mut self.preserved_, (reg, offset))?;
            }
            self.tls_vectors_ = self.reserve(32 * 8, 16)?;
        }
        self.phis_.reset(self.body_.instructions.len())?;
        if has_phi {
            let size = self.plan_phis()?;
            self.phi_area_ = self.reserve(size, 8)?;
        }
        self.reserve(0, 16)?;
        self.stack_pair_ = self.level_ != 0
            && self.frame_ <= 504
            && matches!(self.preserved_.as_slice(), [(_, 0), (_, 8), ..]);
        Ok(())
    }

    pub(super) fn r#move(&mut self, to: u32, from: u32) -> Result<(), BadAlloc> {
        if to != from {
            self.out_.emit(Op::Orr, to, 31, from, 0)?;
        }
        Ok(())
    }

    pub(super) fn constant(&mut self, reg: u32, bits: u64) -> Result<(), BadAlloc> {
        if self.level_ == 0 || bits < 65536 {
            self.out_
                .emit(Op::MovZ, reg, 0, 0, ((bits & 65535) as u32) << 5)?;
            for shift in (16..64).step_by(16) {
                let half = ((bits >> shift) & 65535) as u32;
                if half != 0 {
                    self.out_
                        .emit(Op::MovK, reg, 0, 0, ((shift / 16) << 21) | (half << 5))?;
                }
            }
            return Ok(());
        }
        let width = if bits >> 32 != 0 { 64 } else { 32 };
        let (mut zeros, mut ones) = (0, 0);
        for shift in (0..width).step_by(16) {
            let half = (bits >> shift) & 65535;
            zeros += u32::from(half == 0);
            ones += u32::from(half == 65535);
        }
        let mut mask = 0;
        if zeros.max(ones) + 1 < width / 16 && logical_immediate(bits, width, &mut mask) {
            self.out_.emit(
                if width == 64 { Op::OrrImm } else { Op::OrrImmW },
                reg,
                31,
                0,
                mask,
            )?;
            return Ok(());
        }
        if width == 64 && zeros.max(ones) <= 1 {
            let repeated = ((bits >> 32) & 65535) * 0x0001_0001_0001_0001;
            let changed = bits ^ repeated;
            if changed != 0 && logical_immediate(repeated, 64, &mut mask) {
                let halfword = changed.trailing_zeros() / 16;
                if (changed >> (halfword * 16)) <= 65535 {
                    self.out_.emit(Op::OrrImm, reg, 31, 0, mask)?;
                    self.out_.emit(
                        Op::MovK,
                        reg,
                        0,
                        0,
                        (halfword << 21) | (((bits >> (halfword * 16)) as u32 & 65535) << 5),
                    )?;
                    return Ok(());
                }
            }
        }
        let invert = ones > zeros;
        let fill = if invert { 65535 } else { 0 };
        let mut first = true;
        for shift in (0..width).step_by(16) {
            let half = ((bits >> shift) & 65535) as u32;
            if half == fill && (!first || shift + 16 < width) {
                continue;
            }
            let op = if !first {
                Op::MovK
            } else if !invert {
                Op::MovZ
            } else if width == 32 {
                Op::MovNW
            } else {
                Op::MovN
            };
            let half = if first { half ^ fill } else { half };
            self.out_
                .emit(op, reg, 0, 0, ((shift / 16) << 21) | (half << 5))?;
            first = false;
        }
        Ok(())
    }

    fn save_bank(&mut self, store: bool, simd: bool, first: usize) -> Result<(), Error> {
        let rule = if store {
            FrameRule::Save
        } else {
            FrameRule::Restore
        };
        let dwarf_base = if simd { 64 } else { 0 };
        let mut i = first;
        loop {
            // These vectors are read-only during emission; reborrow the
            // selected bank each iteration so access can borrow the selector.
            let regs = if simd {
                &self.preserved_fp_
            } else {
                &self.preserved_
            };
            let Some(&current) = regs.get(i) else {
                break;
            };
            let offset = current.1;
            if self.level_ != 0
                && offset <= 504
                && let Some(&next) = regs.get(i + 1)
                && next.1 == offset + 8
            {
                i += 1;
                let pair = if simd {
                    if store { Op::StpD } else { Op::LdpD }
                } else if store {
                    Op::StpX
                } else {
                    Op::LdpX
                };
                self.out_.emit(
                    pair,
                    current.0,
                    31,
                    0,
                    (next.0 << 10) | ((offset / 8) << 15),
                )?;
                self.out_.frame_rule(
                    rule,
                    dwarf_base + next.0,
                    self.frame_.wrapping_sub(next.1),
                )?;
            } else if simd {
                let scaled = offset / 8 <= 4095;
                if !scaled {
                    self.base_address(16, 31, offset, 1)?;
                }
                self.out_.emit(
                    if store { Op::StrD } else { Op::LdrD },
                    current.0,
                    if scaled { 31 } else { 16 },
                    0,
                    if scaled { (offset / 8) << 10 } else { 0 },
                )?;
            } else {
                self.access(store, current.0, 31, offset, 8)?;
            }
            self.out_.frame_rule(
                rule,
                dwarf_base + current.0,
                self.frame_.wrapping_sub(offset),
            )?;
            i += 1;
        }
        Ok(())
    }

    pub(super) fn saved_registers(&mut self, store: bool) -> Result<(), Error> {
        self.save_bank(store, false, if self.stack_pair_ { 2 } else { 0 })?;
        self.save_bank(store, true, 0)
    }

    pub(super) fn stack_adjust(&mut self, subtract: bool) -> Result<(), BadAlloc> {
        if self.stack_pair_
            && let &[(first, _), (second, _), ..] = self.preserved_.as_slice()
        {
            let words = self.frame_ / 8;
            let words = (if subtract {
                words.wrapping_neg()
            } else {
                words
            }) & 127;
            self.out_.emit(
                if subtract { Op::StpXPre } else { Op::LdpXPost },
                first,
                31,
                0,
                (words << 15) | (second << 10),
            )?;
            self.out_.frame_rule(
                FrameRule::Offset,
                31,
                if subtract { self.frame_ } else { 0 },
            )?;
            let rule = if subtract {
                FrameRule::Save
            } else {
                FrameRule::Restore
            };
            self.out_.frame_rule(rule, first, self.frame_)?;
            self.out_
                .frame_rule(rule, second, self.frame_.wrapping_sub(8))?;
            return Ok(());
        }
        let op = if subtract { Op::SubI } else { Op::AddI };
        let mut amount = self.frame_;
        while amount >= 4096 {
            let pages = (amount >> 12).min(4095);
            self.out_.emit(op, 31, 31, 0, (1 << 22) | (pages << 10))?;
            amount -= pages << 12;
            self.out_.frame_rule(
                FrameRule::Offset,
                31,
                if subtract {
                    self.frame_ - amount
                } else {
                    amount
                },
            )?;
        }
        if amount != 0 {
            self.out_.emit(op, 31, 31, 0, amount << 10)?;
            self.out_.frame_rule(
                FrameRule::Offset,
                31,
                if subtract { self.frame_ } else { 0 },
            )?;
        }
        Ok(())
    }

    pub(super) fn base_address(
        &mut self,
        reg: u32,
        base: u32,
        mut offset: u32,
        alignment: u32,
    ) -> Result<(), BadAlloc> {
        if alignment > 16 {
            offset = offset.wrapping_add(alignment - 16);
        }
        if offset <= 4095 {
            self.out_.emit(Op::AddI, reg, base, 0, offset << 10)?;
        } else {
            let scratch = if reg == base { 16 } else { reg };
            self.constant(scratch, u64::from(offset))?;
            self.out_.emit(Op::Add, reg, base, scratch, 0x206000)?;
        }
        if alignment > 16 {
            let mut bits = 0;
            while (1u32 << bits) < alignment {
                bits += 1;
            }
            self.out_.emit(
                Op::AndI,
                reg,
                reg,
                0,
                ((64 - bits) << 16) | ((63 - bits) << 10),
            )?;
        }
        Ok(())
    }

    pub(super) fn result_address(&mut self, reg: u32) -> Result<(), Error> {
        if self.result_reg_ != kNoId {
            self.r#move(reg, self.result_reg_)?;
        } else if self.result_pointer_ == kNoId {
            self.r#move(reg, 8)?;
        } else {
            self.access(false, reg, self.frame_base(), self.result_pointer_, 8)?;
        }
        Ok(())
    }

    pub(super) fn home_address(&mut self, reg: u32, temp: TempId) -> Result<(), Error> {
        let temp = temp as usize;
        if let Some(&slot) = self.call_result_slots_.get(temp)
            && slot != kNoId
        {
            self.address(reg, Value::slot(slot))?;
        } else if let (Some(&home), Some(tmp)) = (self.homes_.get(temp), self.body_.temps.get(temp))
        {
            self.base_address(reg, self.frame_base(), home, data_alignment(tmp.r#type))?;
        }
        Ok(())
    }

    pub(super) fn stack_alloc(
        &mut self,
        inst: &super::lowir_instruction_h::Instruction,
    ) -> Result<(), Error> {
        let size = self.type_of(inst.ops[0], Type::scalar(TypeKind::I64));
        self.value(11, inst.ops[0], size)?;
        self.out_.emit(Op::AddI, 9, 31, 0, 0)?;
        self.out_.emit(Op::Sub, 9, 9, 11, 0)?;
        self.out_.emit(Op::AndI, 9, 9, 0, (60 << 16) | (59 << 10))?;
        self.out_.emit(Op::AddI, 31, 9, 0, 0)?;
        self.base_address(9, 9, self.outgoing_, 1)?;
        self.save(9, inst.result, false)
    }

    pub(super) fn extend(&mut self, reg: u32, bits: u32, sign: bool) -> Result<(), BadAlloc> {
        if bits != 0 && bits < 64 {
            self.out_.emit(
                if sign { Op::Sbfm } else { Op::Ubfm },
                reg,
                reg,
                0,
                (bits - 1) << 10,
            )?;
        }
        Ok(())
    }

    pub(super) fn access(
        &mut self,
        store: bool,
        reg: u32,
        mut base: u32,
        mut offset: u32,
        bytes: u32,
    ) -> Result<(), Error> {
        let op = match bytes {
            1 => {
                if store {
                    Op::StrB
                } else {
                    Op::LdrB
                }
            }
            2 => {
                if store {
                    Op::StrH
                } else {
                    Op::LdrH
                }
            }
            4 => {
                if store {
                    Op::StrW
                } else {
                    Op::LdrW
                }
            }
            8 => {
                if store {
                    Op::StrX
                } else {
                    Op::LdrX
                }
            }
            _ => {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unsupported AArch64 scalar memory width",
                )?)?
                .into());
            }
        };
        if !offset.is_multiple_of(bytes) || offset / bytes >= 4096 {
            let mut scratch = 16;
            if base == scratch || (store && reg == scratch) {
                scratch = if base == 17 || (store && reg == 17) {
                    15
                } else {
                    17
                };
            }
            self.constant(scratch, u64::from(offset))?;
            // ADD (extended register), UXTX, admits SP as the base.
            self.out_.emit(Op::Add, scratch, base, scratch, 0x206000)?;
            base = scratch;
            offset = 0;
        }
        self.out_.emit(op, reg, base, 0, (offset / bytes) << 10)?;
        Ok(())
    }

    pub(super) fn type_of(&self, value: Value, fallback: Type) -> Type {
        if value.kind == ValueKind::Temp {
            return self
                .body_
                .temps
                .get(value.index as usize)
                .map_or(fallback, |t| t.r#type);
        }
        if value.kind == ValueKind::Slot {
            return self
                .body_
                .slots
                .get(value.index as usize)
                .map_or(fallback, |s| s.r#type);
        }
        fallback
    }

    pub(super) fn address_register(&mut self, operand: Value, scratch: u32) -> Result<u32, Error> {
        if operand.is(ValueKind::Temp)
            && let Some(&reg) = self.registers_.get(operand.index as usize)
            && reg != kNoId
        {
            return Ok(reg);
        }
        self.address(scratch, operand)?;
        Ok(scratch)
    }

    pub(super) fn address(&mut self, reg: u32, operand: Value) -> Result<(), Error> {
        let index = operand.index as usize;
        if operand.is(ValueKind::Slot) && operand.index == self.result_slot_ {
            self.result_address(reg)?;
        } else if operand.kind == ValueKind::Slot {
            if let (Some(&offset), Some(slot)) =
                (self.slots_.get(index), self.body_.slots.get(index))
            {
                self.base_address(reg, self.frame_base(), offset, data_alignment(slot.r#type))?;
            }
        } else if operand.kind == ValueKind::Temp
            && self
                .body_
                .temps
                .get(index)
                .is_some_and(|t| memory_value(t.r#type))
        {
            self.home_address(reg, operand.index)?;
        } else if operand.kind == ValueKind::Symbol {
            let Some(symbol) = self.program_.symbols.get(index) else {
                return Ok(());
            };
            if symbol.metadata.facts.storage == GSM_THREAD_LOCAL {
                if self.named_.darwin {
                    self.darwin_tls_address(reg, operand.index)?;
                } else if self.loaded_ {
                    self.tls_descriptor_address(reg, operand.index)?;
                } else if self.pic_ || symbol.kind != SymbolKind::GlobalDefinition {
                    let tp = if reg == 16 { 17 } else { 16 };
                    self.out_
                        .reference(Op::Adrp, Fixup::TlsPage, operand.index, reg, 0)?;
                    self.out_
                        .reference(Op::LdrX, Fixup::TlsGotLoad, operand.index, reg, reg)?;
                    self.out_.emit(Op::ReadThreadPointer, tp, 0, 0, 0)?;
                    self.out_.emit(Op::Add, reg, tp, reg, 0)?;
                } else {
                    self.out_.emit(Op::ReadThreadPointer, reg, 0, 0, 0)?;
                    self.out_
                        .reference(Op::AddPageI, Fixup::TlsHi, operand.index, reg, reg)?;
                    self.out_
                        .reference(Op::AddI, Fixup::TlsLo, operand.index, reg, reg)?;
                }
                return Ok(());
            }
            // An absent weak ELF import must have address zero.
            let weak_import = !self.named_.darwin
                && symbol.metadata.facts.binding == SBM_WEAK
                && (symbol.kind == SymbolKind::FunctionDeclaration
                    || symbol.kind == SymbolKind::GlobalDeclaration);
            let got = weak_import || self.may_be_elsewhere(operand.index);
            self.out_.reference(
                Op::Adrp,
                if got { Fixup::GotPage } else { Fixup::Page },
                operand.index,
                reg,
                0,
            )?;
            self.out_.reference(
                if got { Op::LdrX } else { Op::AddI },
                if got {
                    Fixup::GotLoad
                } else {
                    Fixup::PageOffset
                },
                operand.index,
                reg,
                reg,
            )?;
        } else {
            self.value(reg, operand, self.program_.pointer_type())?;
        }
        Ok(())
    }

    pub(super) fn value(&mut self, reg: u32, operand: Value, r#type: Type) -> Result<(), Error> {
        if (!r#type.is_integer() && !r#type.is_pointer() && !r#type.is_float())
            || storage_bytes(r#type) > 8
        {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 scalar type",
            )?)?
            .into());
        }
        let index = operand.index as usize;
        match operand.kind {
            ValueKind::Integer => {
                if let Some(&literal) = self.body_.literals.get(index) {
                    let bits = integer_bits(r#type.kind());
                    let mask = if bits != 0 && bits < 64 {
                        (1u64 << bits) - 1
                    } else {
                        u64::MAX
                    };
                    self.constant(
                        reg,
                        if r#type.is_float() {
                            integer_as_float(r#type.kind(), &literal, false)?.low
                        } else {
                            literal.low & mask
                        },
                    )?;
                }
            }
            ValueKind::Float => {
                if let Some(lit) = self.body_.literals.get(index) {
                    self.constant(reg, lit.low)?;
                }
            }
            ValueKind::Temp => {
                let Some(tmp) = self.body_.temps.get(index) else {
                    return Ok(());
                };
                let actual = tmp.r#type;
                if memory_value(actual) {
                    self.address(reg, operand)?;
                    if !r#type.is_pointer() {
                        self.access(false, reg, reg, 0, storage_bytes(r#type) as u32)?;
                    }
                } else if let Some(&slot) = self.remat_slots_.get(index)
                    && slot != kNoId
                {
                    self.address(reg, Value::slot(slot))?;
                } else if let Some(&vec_reg) = self.vectors_.get(index)
                    && vec_reg != kNoId
                {
                    self.fp_move(false, vec_reg, reg, actual)?;
                } else if let Some(&gp_reg) = self.registers_.get(index)
                    && gp_reg != kNoId
                {
                    self.r#move(reg, gp_reg)?;
                } else if let Some(&home) = self.homes_.get(index) {
                    self.access(
                        false,
                        reg,
                        self.frame_base(),
                        home,
                        if actual.kind() == TypeKind::F32 { 4 } else { 8 },
                    )?;
                }
            }
            ValueKind::Slot => {
                self.address(reg, operand)?;
                self.access(false, reg, reg, 0, storage_bytes(r#type) as u32)?;
            }
            ValueKind::Symbol => self.address(reg, operand)?,
            _ => {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unsupported AArch64 operand",
                )?)?
                .into());
            }
        }
        Ok(())
    }

    pub(super) fn save(
        &mut self,
        reg: u32,
        temp: TempId,
        mut normalized: bool,
    ) -> Result<(), Error> {
        let index = temp as usize;
        let Some(tmp) = self.body_.temps.get(index) else {
            return Ok(());
        };
        let r#type = tmp.r#type;
        if (!r#type.is_integer() && !r#type.is_pointer() && !r#type.is_float())
            || storage_bytes(r#type) > 8
        {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 result type",
            )?)?
            .into());
        }
        let bits = integer_bits(r#type.kind());
        if self.loose_.get(index).copied().unwrap_or(0) != 0 {
            normalized = true;
        }
        let reg_home = self.registers_.get(index).copied().unwrap_or(kNoId);
        if !normalized && bits != 0 && bits < 64 && reg_home != kNoId {
            if bits == 32 {
                self.out_.emit(Op::OrrW, reg_home, 31, reg, 0)?;
            } else {
                self.out_
                    .emit(Op::Ubfm, reg_home, reg, 0, (bits - 1) << 10)?;
            }
            return Ok(());
        }
        if !normalized {
            self.extend(reg, bits, false)?;
        }
        if let Some(&vec_reg) = self.vectors_.get(index)
            && vec_reg != kNoId
        {
            self.fp_move(true, vec_reg, reg, r#type)?;
        } else if reg_home != kNoId {
            self.r#move(reg_home, reg)?;
        } else if let Some(&home) = self.homes_.get(index) {
            self.access(true, reg, self.frame_base(), home, 8)?;
        }
        Ok(())
    }
}

pub struct InstructionOptions {
    pub minimize_size: bool,
    pub contract_float: bool,
    pub fixed_x18: bool,
    pub general_regs_only: bool,
    pub loaded: bool,
    pub movable: bool,
}
