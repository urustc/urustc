use super::aarch64_abi_h::{Argument, Arguments, Bank, classify, memory_value};
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::{BitTest, Fixup, FrameRule, Op};
use super::aarch64_selector_h::{CallLayout, Selector, Source};
use super::aarch64_shrink_wrap_h::Epilogue;
use super::allocation_cpp::Error;

use super::function_ir_h::for_each_operand_const;
use super::ir_symbol_model_h::{
    AggregateElement, CAM_FIXED, CAM_VARIADIC, PPM_INDIRECT_RESULT, SBM_INTERNAL,
};
use super::lowir_instruction_h::{
    BlockId, InstId, Instruction, Parameter, Signature, SymbolId, TempId, Value, kNoId, kTailCall,
};
use super::lowir_model_h::IF_VOLATILE;
use super::lowir_program_h::SymbolKind;
use super::lowir_types_h::{
    BinaryOp, Opcode, Type, TypeKind, ValueKind, data_alignment, integer_bits, is_unsigned,
    storage_bytes,
};
use super::machine_call_arguments_h::{argument_shape, call_argument_types};
use super::machine_parallel_register_moves_h::{
    ScalarTransfer, kSmallTransfers, kTransferLiteral, kTransferSaved, parallel_scalar_transfers,
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

impl Selector<'_> {
    pub(super) fn darwin_tls_address(&mut self, reg: u32, symbol: SymbolId) -> Result<(), Error> {
        self.out_.emit(Op::SubI, 31, 31, 0, 48 << 10)?;
        if !self.dynamic_stack_ {
            self.out_
                .frame_rule(FrameRule::Offset, 31, self.frame_.wrapping_add(48))?;
        }
        self.access(true, 0, 31, 0, 8)?;
        self.access(true, 16, 31, 8, 8)?;
        self.access(true, 17, 31, 16, 8)?;
        self.access(true, 30, 31, 24, 8)?;
        self.out_
            .reference(Op::Adrp, Fixup::TlvPage, symbol, 0, 0)?;
        self.out_
            .reference(Op::LdrX, Fixup::TlvLoad, symbol, 0, 0)?;
        self.access(false, 16, 0, 0, 8)?;
        self.out_.emit(Op::Blr, 0, 16, 0, 0)?;
        self.access(true, 0, 31, 32, 8)?;
        self.access(false, 0, 31, 0, 8)?;
        self.access(false, 16, 31, 8, 8)?;
        self.access(false, 17, 31, 16, 8)?;
        self.access(false, 30, 31, 24, 8)?;
        self.access(false, reg, 31, 32, 8)?;
        self.out_.emit(Op::AddI, 31, 31, 0, 48 << 10)?;
        if !self.dynamic_stack_ {
            self.out_.frame_rule(FrameRule::Offset, 31, self.frame_)?;
        }
        Ok(())
    }

    /// Asks a thread-local's descriptor for its offset from the thread pointer.
    /// This holds in a library that a running program loads, and a linker that
    /// makes a program replaces the four instructions of the call. They have to
    /// use x0 and x1 for that.
    pub(super) fn tls_descriptor_address(
        &mut self,
        reg: u32,
        symbol: SymbolId,
    ) -> Result<(), Error> {
        let below = if self.dynamic_stack_ {
            None
        } else {
            Some(self.frame_)
        };
        self.out_.emit(Op::SubI, 31, 31, 0, 32 << 10)?;
        if let Some(frame) = below {
            self.out_
                .frame_rule(FrameRule::Offset, 31, frame.wrapping_add(32))?;
        }
        self.out_.emit(Op::StpX, 0, 31, 0, 1 << 10)?;
        self.access(true, 30, 31, 16, 8)?;
        self.out_
            .reference(Op::Adrp, Fixup::TlsDescriptorPage, symbol, 0, 0)?;
        self.out_
            .reference(Op::LdrX, Fixup::TlsDescriptorLoad, symbol, 1, 0)?;
        self.out_
            .reference(Op::AddI, Fixup::TlsDescriptorOffset, symbol, 0, 0)?;
        self.out_
            .reference(Op::Blr, Fixup::TlsDescriptorCall, symbol, 0, 1)?;
        self.out_.emit(Op::ReadThreadPointer, 1, 0, 0, 0)?;
        self.out_.emit(Op::Add, reg, 1, 0, 0)?;
        self.access(false, 30, 31, 16, 8)?;
        if reg != 0 {
            self.access(false, 0, 31, 0, 8)?;
        }
        if reg != 1 {
            self.access(false, 1, 31, 8, 8)?;
        }
        self.out_.emit(Op::AddI, 31, 31, 0, 32 << 10)?;
        if let Some(frame) = below {
            self.out_.frame_rule(FrameRule::Offset, 31, frame)?;
        }
        Ok(())
    }

    pub(super) fn fp_move(
        &mut self,
        to_fp: bool,
        fp: u32,
        gp: u32,
        r#type: Type,
    ) -> Result<(), BadAlloc> {
        let single = r#type.kind() == TypeKind::F32;
        if to_fp {
            self.out_
                .emit(if single { Op::FmovSW } else { Op::FmovDX }, fp, gp, 0, 0)
        } else {
            self.out_
                .emit(if single { Op::FmovWS } else { Op::FmovXD }, gp, fp, 0, 0)
        }
    }

    pub(super) fn copy_value(&mut self, dst: u32, src: Value, r#type: Type) -> Result<(), Error> {
        if r#type.kind() == TypeKind::V128 {
            let reg = self.vector_value(src, 16)?;
            self.out_.emit(Op::StrQ, reg, dst, 0, 0)?;
            return Ok(());
        }
        if r#type.kind() == TypeKind::I128 && src.is(ValueKind::Integer) {
            self.pair(src, 16, 17)?;
            self.access(true, 16, dst, 0, 8)?;
            return self.access(true, 17, dst, 8, 8);
        }
        if let Some(words) = self.words_.of(src) {
            return self.store_words(words, dst);
        }
        let src = self.address_register(src, 11)?;
        self.copy_bytes(dst, src, storage_bytes(r#type))
    }

    pub(super) fn transfer(
        &mut self,
        load: bool,
        arg: &Argument,
        object: Value,
        r#type: Type,
    ) -> Result<(), Error> {
        let mut base = 10;
        let mut displacement = 0;
        let general = arg.bank == Bank::General;
        let pair = self.level_ != 0 && general && arg.pieces == 2 && storage_bytes(r#type) == 16;
        let simd_pair =
            self.level_ != 0 && arg.bank == Bank::Simd && arg.pieces >= 2 && arg.piece_bytes >= 4;
        let piece = if general { 8 } else { arg.piece_bytes };
        let place = self.type_of(object, r#type);
        if self.level_ != 0 && (general || simd_pair) && data_alignment(place) <= 16 {
            let offset = if object.is(ValueKind::Slot) {
                self.slots_[object.index as usize]
            } else if object.is(ValueKind::Temp) && memory_value(place) {
                self.homes_[object.index as usize]
            } else {
                kNoId
            };
            let limit = if pair || simd_pair {
                (if arg.pieces >= 4 { 61 } else { 63 }) * piece
            } else {
                4080
            };
            if offset <= limit && offset % piece == 0 {
                base = self.frame_base();
                displacement = offset;
            }
        }
        if base == 10 {
            self.address(base, object)?;
        }
        if pair {
            self.out_.emit(
                if load { Op::LdpX } else { Op::StpX },
                arg.first,
                base,
                0,
                ((arg.first + 1) << 10) | ((displacement / 8) << 15),
            )?;
            return Ok(());
        }
        let mut i = 0;
        while i < arg.pieces {
            if general {
                let reg = arg.first + i;
                let mut offset = 0;
                let bytes = 8.min(storage_bytes(r#type).wrapping_sub(u64::from(i * 8))) as u32;
                for chunk in [8, 4, 2, 1] {
                    if bytes & chunk == 0 {
                        continue;
                    }
                    let part = if offset != 0 { 15 } else { reg };
                    if !load && offset != 0 {
                        self.out_
                            .emit(Op::Ubfm, 15, reg, 0, ((offset * 8) << 16) | (63 << 10))?;
                    }
                    self.access(!load, part, base, displacement + i * 8 + offset, chunk)?;
                    if load && offset != 0 {
                        self.out_.emit(Op::Orr, reg, reg, 15, (offset * 8) << 10)?;
                    }
                    offset += chunk;
                }
            } else {
                let slot = displacement / piece + i;
                if simd_pair && i + 1 < arg.pieces {
                    let op = match piece {
                        16 => {
                            if load {
                                Op::LdpQ
                            } else {
                                Op::StpQ
                            }
                        }
                        8 => {
                            if load {
                                Op::LdpD
                            } else {
                                Op::StpD
                            }
                        }
                        _ => {
                            if load {
                                Op::LdpS
                            } else {
                                Op::StpS
                            }
                        }
                    };
                    self.out_.emit(
                        op,
                        arg.first + i,
                        base,
                        0,
                        ((arg.first + i + 1) << 10) | (slot << 15),
                    )?;
                    i += 1;
                } else {
                    let op = match piece {
                        16 => {
                            if load {
                                Op::LdrQ
                            } else {
                                Op::StrQ
                            }
                        }
                        8 => {
                            if load {
                                Op::LdrD
                            } else {
                                Op::StrD
                            }
                        }
                        2 => {
                            if load {
                                Op::LdrHalf
                            } else {
                                Op::StrHalf
                            }
                        }
                        _ => {
                            if load {
                                Op::LdrS
                            } else {
                                Op::StrS
                            }
                        }
                    };
                    self.out_.emit(op, arg.first + i, base, 0, slot << 10)?;
                }
            }
            i += 1;
        }
        Ok(())
    }

    /// Puts the two words that arrive in `arg` where the temporaries `words`
    /// live. The words that are not read are `kNoId` or have no uses.
    fn receive(&mut self, words: [TempId; 2], arg: &Argument) -> Result<(), Error> {
        let read = words.map(|word| word != kNoId && self.uses_[word as usize] != 0);
        let place = [0, 1].map(|k| read[k].then(|| self.registers_[words[k] as usize]));
        if arg.bank == Bank::Stack {
            for k in 0..2 {
                if let Some(reg) = place[k] {
                    let reg = if reg == kNoId { 10 } else { reg };
                    let offset = self.frame_.wrapping_add(arg.first + 8 * k as u32);
                    self.access(false, reg, self.frame_base(), offset, 8)?;
                    self.save(reg, words[k], true)?;
                }
            }
            return Ok(());
        }
        let mut from = [arg.first, arg.first + 1];
        let mut order = [0, 1];
        if place[0] == Some(from[1]) && read[1] {
            if place[1] == Some(from[0]) {
                self.r#move(9, from[0])?;
                from[0] = 9;
            }
            order = [1, 0];
        }
        for k in order {
            if read[k] {
                self.save(from[k], words[k], true)?;
            }
        }
        Ok(())
    }

    pub(super) fn parameter(&mut self, id: TempId, arg: &Argument) -> Result<(), Error> {
        let index = id as usize;
        if let Some(words) = self.words_.received(id) {
            return self.receive(words, arg);
        }
        if arg.pieces == 0 || (self.level_ != 0 && self.uses_[index] == 0) {
            return Ok(());
        }
        let r#type = self.body_.temps[index].r#type;
        if !self.parameter_words_.is_empty() && self.parameter_words_[index] != 0 {
            let reg = u32::from(self.parameter_words_[index]);
            self.r#move(reg, arg.first)?;
            self.r#move(reg + 1, arg.first + 1)?;
            return Ok(());
        }
        let offset = self.frame_.wrapping_add(arg.first);
        if r#type.kind() == TypeKind::V128 {
            if arg.bank == Bank::Stack {
                self.frame_address(10, offset)?;
                self.out_.emit(Op::LdrQ, 16, 10, 0, 0)?;
            }
            self.save_vector(
                if arg.bank == Bank::Stack {
                    16
                } else {
                    arg.first
                },
                id,
            )?;
        } else if memory_value(r#type) {
            if arg.indirect || arg.bank == Bank::Stack {
                self.home_address(10, id)?;
                if !arg.indirect {
                    self.frame_address(11, offset)?;
                } else if arg.bank == Bank::Stack {
                    self.access(false, 11, self.frame_base(), offset, 8)?;
                } else {
                    self.r#move(11, arg.first)?;
                }
                self.copy_bytes(10, 11, storage_bytes(r#type))?;
            } else {
                self.transfer(false, arg, Value::temp(id), r#type)?;
            }
        } else {
            if arg.bank == Bank::Simd && self.vectors_[index] != kNoId {
                self.vector_move(self.vectors_[index], arg.first)?;
                return Ok(());
            }
            if self.level_ != 0 && arg.bank == Bank::General && self.registers_[index] != kNoId {
                return self.save(arg.first, id, false);
            }
            let dest = if self.registers_[index] == kNoId {
                10
            } else {
                self.registers_[index]
            };
            if arg.bank == Bank::Stack {
                self.access(
                    false,
                    dest,
                    self.frame_base(),
                    offset,
                    storage_bytes(r#type) as u32,
                )?;
            } else if arg.bank == Bank::Simd {
                self.fp_move(false, arg.first, dest, r#type)?;
            } else {
                self.r#move(dest, arg.first)?;
            }
            self.save(
                dest,
                id,
                self.level_ != 0 && arg.bank == Bank::Stack && r#type.kind() != TypeKind::I1,
            )?;
        }
        Ok(())
    }

    /// The instruction that does the work of a compiler runtime function
    /// between `_Float16` and another type. Every Armv8-A processor has it, so
    /// the platform's runtime library does not define the function. Its
    /// argument and its result are both in the first vector register.
    fn half_conversion(
        &self,
        inst: &Instruction,
        signature: &Signature,
        params: &[Parameter],
    ) -> Option<Op> {
        let half = AggregateElement::F16;
        let converts = signature.boundary.result_shape.element == half
            || params.iter().any(|p| p.metadata.shape.element == half);
        if !converts || params.len() != 1 || !inst.ops[0].is(ValueKind::Symbol) {
            return None;
        }
        let symbol = &self.program_.symbols[inst.ops[0].index as usize];
        if symbol.kind != SymbolKind::FunctionDeclaration {
            return None;
        }
        let name = match symbol.metadata.object {
            0 => symbol.name,
            object => object,
        };
        match self.program_.spelling_cstr(name).to_bytes() {
            b"__extendhfsf2" => Some(Op::FcvtSH),
            b"__truncsfhf2" => Some(Op::FcvtHS),
            b"__truncdfhf2" => Some(Op::FcvtHD),
            _ => None,
        }
    }

    pub(super) fn call_layout(&self, inst: &Instruction) -> Result<CallLayout, Error> {
        let signature = self.program_.call_signature(inst);
        let Some(signature) = signature.filter(|sig| {
            inst.extra_count >= sig.parameter_count
                && (sig.boundary.arity != CAM_FIXED || inst.extra_count == sig.parameter_count)
        }) else {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"invalid AArch64 call boundary",
            )?)?
            .into());
        };
        let start = signature.first_parameter as usize;
        let params = &self.program_.parameters[start..start + signature.parameter_count as usize];
        let mut plan = CallLayout {
            args: Vec::new(),
            types: Vec::new(),
            copies: Vec::new(),
            size: 0,
            parallel: false,
            tail: false,
            block: kNoId,
            saved_args: 0,
            preserved_callers: 0,
            saved_simd: 0,
            convert: self.half_conversion(inst, signature, params),
            sources: Vec::new(),
        };
        call_argument_types(self.body_, inst, signature, params, &mut plan.types)?;
        let mut layout = Arguments::new(self.named_.darwin);
        for (i, &argument_type) in plan.types.iter().enumerate() {
            let named = i < signature.parameter_count as usize;
            let shape = if named {
                params[i].metadata.shape
            } else {
                argument_shape(self.body_, inst, i as u32)
            };
            let arg = if named && params[i].metadata.pass == PPM_INDIRECT_RESULT {
                Argument {
                    bank: Bank::General,
                    first: 8,
                    pieces: 1,
                    piece_bytes: 8,
                    indirect: false,
                }
            } else {
                layout.next(argument_type, shape, !named)?
            };
            vector::push(&mut plan.args, arg)?;
        }
        let mut bytes = u64::from(layout.stack);
        vector::resize(&mut plan.copies, plan.args.len(), 0)?;
        for i in 0..plan.args.len() {
            if plan.args[i].indirect {
                bytes = bytes.wrapping_add(15) & !15;
                plan.copies[i] = bytes as u32;
                bytes = bytes.wrapping_add(
                    storage_bytes(plan.types[i])
                        .wrapping_add(u64::from(data_alignment(plan.types[i]).max(16) - 16)),
                );
                if bytes > i32::MAX as u64 {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"AArch64 call frame too large",
                    )?)?
                    .into());
                }
            }
        }
        plan.size = bytes as u32;
        self.pass_words(inst, &mut plan)?;
        plan.parallel = self.level_ != 0
            && inst.ops[0].is(ValueKind::Symbol)
            && bytes == 0
            && !plan.args.is_empty()
            && plan.args.len() <= kSmallTransfers;
        let mut i = 0;
        while plan.parallel && i < plan.args.len() {
            let arg = &plan.args[i];
            let r#type = plan.types[i];
            plan.parallel = arg.bank == Bank::General
                && arg.pieces == 1
                && !arg.indirect
                && (r#type.is_integer() || r#type.is_pointer())
                && !memory_value(r#type)
                && match plan.source(self.body_, inst, i) {
                    Source::Constant(_) => true,
                    Source::Operand(src) => {
                        src.is(ValueKind::Integer)
                            || (src.is(ValueKind::Temp)
                                && !memory_value(self.body_.temps[src.index as usize].r#type))
                    }
                };
            i += 1;
        }
        Ok(plan)
    }

    /// Passes the words of each `i128` that is known as two words as two
    /// arguments, in the registers or the stack words that the pair occupies.
    fn pass_words(&self, inst: &Instruction, plan: &mut CallLayout) -> Result<(), Error> {
        let operands = &self.body_.operands[inst.extra_first as usize..][..plan.args.len()];
        if !operands.iter().any(|&src| self.words_.of(src).is_some()) {
            return Ok(());
        }
        // An `i128` is never passed by its address.
        let count = 2 * operands.len();
        let args = std::mem::take(&mut plan.args);
        let types = std::mem::take(&mut plan.types);
        let copies = std::mem::take(&mut plan.copies);
        vector::reserve(&mut plan.args, count)?;
        vector::reserve(&mut plan.types, count)?;
        vector::reserve(&mut plan.copies, count)?;
        vector::reserve(&mut plan.sources, count)?;
        for (i, &src) in operands.iter().enumerate() {
            let Some(words) = self.words_.of(src) else {
                plan.args.push(args[i]);
                plan.types.push(types[i]);
                plan.copies.push(copies[i]);
                plan.sources.push(Source::Operand(src));
                continue;
            };
            let step = if args[i].bank == Bank::Stack { 8 } else { 1 };
            for (word, first) in words.into_iter().zip([args[i].first, args[i].first + step]) {
                plan.args.push(Argument {
                    first,
                    pieces: 1,
                    ..args[i]
                });
                plan.types.push(Type::scalar(TypeKind::I64));
                plan.copies.push(0);
                plan.sources.push(word.into());
            }
        }
        Ok(())
    }

    pub(super) fn pass(
        &mut self,
        arg: &Argument,
        src: Value,
        r#type: Type,
        copy_offset: u32,
    ) -> Result<(), Error> {
        if arg.pieces == 0 {
            return Ok(());
        }
        if arg.indirect {
            self.base_address(10, 31, copy_offset, data_alignment(r#type))?;
            self.copy_value(10, src, r#type)?;
            if arg.bank == Bank::Stack {
                self.access(true, 10, 31, arg.first, 8)?;
            } else {
                self.r#move(arg.first, 10)?;
            }
        } else if r#type.kind() == TypeKind::V128 && arg.bank == Bank::Simd {
            let reg = self.vector_value(src, 16)?;
            self.vector_move(arg.first, reg)?;
        } else if arg.bank == Bank::Simd && r#type.is_float() && !memory_value(r#type) {
            let reg = self.fp_operand(src, r#type, 16)?;
            self.vector_move(arg.first, reg)?;
        } else if r#type.kind() == TypeKind::I128 && arg.bank == Bank::General {
            self.pair(src, arg.first, arg.first + 1)?;
        } else if memory_value(r#type) {
            if arg.bank == Bank::Stack {
                self.base_address(10, 31, arg.first, 1)?;
                self.copy_value(10, src, r#type)?;
            } else {
                self.transfer(true, arg, src, r#type)?;
            }
        } else if arg.bank == Bank::General {
            self.value(arg.first, src, r#type)?;
            if self.named_.darwin && r#type.is_integer() && integer_bits(r#type.kind()) < 32 {
                self.extend(
                    arg.first,
                    integer_bits(r#type.kind()),
                    !is_unsigned(r#type.kind()) && r#type.kind() != TypeKind::I1,
                )?;
            }
        } else {
            let reg = self.operand_register(src, r#type, 10)?;
            if arg.bank == Bank::Stack {
                self.access(true, reg, 31, arg.first, storage_bytes(r#type) as u32)?;
            } else {
                self.fp_move(true, arg.first, reg, r#type)?;
            }
        }
        Ok(())
    }

    pub(super) fn pass_parallel(
        &mut self,
        inst: &Instruction,
        layout: &CallLayout,
    ) -> Result<(), Error> {
        let mut moves = [ScalarTransfer {
            destination: 0,
            source: 0,
        }; kSmallTransfers];
        let count = layout.args.len();
        for (i, move_entry) in moves[..count].iter_mut().enumerate() {
            let reg = match layout.source(self.body_, inst, i) {
                Source::Operand(src) if src.is(ValueKind::Temp) => {
                    self.registers_[src.index as usize]
                }
                _ => kNoId,
            };
            *move_entry = ScalarTransfer {
                destination: layout.args[i].first,
                source: if reg == kNoId { kTransferLiteral } else { reg },
            };
        }
        // The resolver changes only sources. Both callbacks can read the
        // destination directly from the live call layout.
        parallel_scalar_transfers::<kSmallTransfers, _, Error>(
            &mut moves[..count],
            self,
            |this, i| Ok(this.r#move(15, layout.args[i].first)?),
            |this, i, reg| {
                let dst = layout.args[i].first;
                if reg == kTransferLiteral {
                    match layout.source(this.body_, inst, i) {
                        Source::Operand(src) => this.value(dst, src, layout.types[i])?,
                        Source::Constant(bits) => this.constant(dst, bits)?,
                    }
                } else {
                    this.r#move(dst, if reg == kTransferSaved { 15 } else { reg })?;
                }
                Ok(())
            },
        )?;
        if self.named_.darwin {
            for i in 0..count {
                let r#type = layout.types[i];
                if r#type.is_integer() && integer_bits(r#type.kind()) < 32 {
                    self.extend(
                        layout.args[i].first,
                        integer_bits(r#type.kind()),
                        !is_unsigned(r#type.kind()) && r#type.kind() != TypeKind::I1,
                    )?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn tail_compatible(&self, inst: &Instruction, layout: &CallLayout) -> bool {
        if inst.next == kNoId
            || !inst.ops[0].is(ValueKind::Symbol)
            || layout.size != 0
            || (memory_value(inst.r#type) && inst.r#type.kind() != TypeKind::I128)
            || inst.r#type != self.signature_.result
        {
            return false;
        }
        let callee = self
            .program_
            .call_signature(inst)
            .expect("planned call has a signature");
        if callee.boundary.arity == CAM_VARIADIC {
            return false;
        }
        let ret = &self.body_.instructions[inst.next as usize];
        if ret.op != Opcode::Return
            || (!inst.r#type.is_void() && ret.ops[0] != Value::temp(inst.result))
        {
            return false;
        }
        !(inst.r#type.is_integer()
            && integer_bits(inst.r#type.kind()) <= 32
            && self.program_.symbols[self.symbol_ as usize]
                .metadata
                .facts
                .binding
                == SBM_INTERNAL
            && self.program_.symbols[inst.ops[0].index as usize]
                .metadata
                .facts
                .binding
                != SBM_INTERNAL)
    }

    pub(super) fn projected_call(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        if !inst.r#type.is_object()
            || storage_bytes(inst.r#type) > 16
            || inst.next == kNoId
            || inst.result == kNoId
            || self.uses_[inst.result as usize] != 1
            || !self.out_.exceptions.is_null()
            || self.dynamic_stack_
        {
            return Ok(kNoId);
        }
        let address = &self.body_.instructions[inst.next as usize];
        if address.op != Opcode::Addr
            || !address.ops[0].is(ValueKind::Slot)
            || address.next == kNoId
        {
            return Ok(kNoId);
        }
        let slot = address.ops[0].index;
        let base = Value::temp(address.result);
        let copy = &self.body_.instructions[address.next as usize];
        if slot == self.result_slot_
            || copy.op != Opcode::CopyObject
            || copy.ops[0] != Value::temp(inst.result)
            || copy.ops[1] != base
            || copy.immediate != storage_bytes(inst.r#type) as i64
            || self.body_.slots[slot as usize].r#type != inst.r#type
        {
            return Ok(kNoId);
        }
        let callee = self
            .program_
            .call_signature(inst)
            .expect("planned call has a signature");
        if classify(inst.r#type, callee.boundary.result_shape)?.bank != Bank::General {
            return Ok(kNoId);
        }
        #[derive(Clone, Copy)]
        struct Field {
            result: TempId,
            offset: u32,
            bits: u32,
        }
        let mut fields = [Field {
            result: kNoId,
            offset: 0,
            bits: 0,
        }; 8];
        let mut count = 0;
        let mut reads = 1;
        let mut last = address.next;
        while self.body_.instructions[last as usize].next != kNoId && count < 8 {
            let mut i = self.body_.instructions[last as usize].next;
            let index = &self.body_.instructions[i as usize];
            let mut ptr = base;
            let mut offset = 0;
            if index.op == Opcode::Index
                && index.ops[0] == base
                && index.ops[1].is(ValueKind::Integer)
                && self.uses_[index.result as usize] == 1
                && index.next != kNoId
            {
                let step = self.body_.literals[index.ops[1].index as usize];
                let scale = storage_bytes(index.r#type);
                if step.high != 0
                    || step.low > 15
                    || scale == 0
                    || scale > 16
                    || scale * step.low >= storage_bytes(inst.r#type)
                {
                    break;
                }
                offset = (scale * step.low) as u32;
                ptr = Value::temp(index.result);
                i = index.next;
            }
            let load = &self.body_.instructions[i as usize];
            let bits = if load.r#type.is_pointer() {
                64
            } else {
                integer_bits(load.r#type.kind())
            };
            if load.op != Opcode::Load
                || (load.flags & IF_VOLATILE.0) != 0
                || load.ops[0] != ptr
                || bits == 0
                || bits > 64
                || self.registers_[load.result as usize] == kNoId
                || storage_bytes(load.r#type) > storage_bytes(inst.r#type) - u64::from(offset)
                || offset % 8 * 8 + bits > 64
            {
                break;
            }
            reads += 1;
            fields[count] = Field {
                result: load.result,
                offset,
                bits,
            };
            count += 1;
            last = i;
        }
        if count == 0 || reads != self.uses_[address.result as usize] {
            return Ok(kNoId);
        }
        if self.slot_mentions_.is_empty() {
            vector::resize(&mut self.slot_mentions_, self.body_.slots.len(), 0)?;
            for &b in &self.body_.layout {
                let mut i = self.body_.blocks[b as usize].first;
                while i != kNoId {
                    let usage = &self.body_.instructions[i as usize];
                    if usage.op == Opcode::FrameAddress || usage.op == Opcode::Asm {
                        self.slot_mentions_.fill(2);
                        return Ok(kNoId);
                    }
                    for_each_operand_const::<BadAlloc>(self.body_, usage, |v| {
                        if v.is(ValueKind::Slot) {
                            let mentions = &mut self.slot_mentions_[v.index as usize];
                            *mentions = mentions.wrapping_add(1);
                        }
                        Ok(())
                    })?;
                    i = usage.next;
                }
            }
        }
        if self.slot_mentions_[slot as usize] != 1 {
            return Ok(kNoId);
        }
        let index = self.call_layout_index(inst);
        let layout = &self.calls_[index];
        if layout.saved_args != 0 || layout.saved_simd != 0 || layout.tail {
            return Ok(kNoId);
        }
        self.with_call_layout(index, |selector, layout| {
            selector.emit_call(inst, layout, true)
        })?;
        let mut src = [0, 1];
        for k in 0..count {
            let field = fields[k];
            let dest = self.registers_[field.result as usize];
            let piece = (field.offset / 8) as usize;
            let shift = (field.offset % 8) * 8;
            if dest < 2 && src[dest as usize] == dest && !(piece as u32 == dest && field.bits == 64)
            {
                for later in &fields[k + 1..count] {
                    if later.offset / 8 == dest {
                        src[dest as usize] = 10 + dest;
                        self.r#move(src[dest as usize], dest)?;
                        break;
                    }
                }
            }
            if field.bits == 64 {
                self.r#move(dest, src[piece])?;
            } else if shift == 0 && field.bits == 32 {
                self.out_.emit(Op::OrrW, dest, 31, src[piece], 0)?;
            } else {
                self.out_.emit(
                    Op::Ubfm,
                    dest,
                    src[piece],
                    0,
                    (shift << 16) | ((shift + field.bits - 1) << 10),
                )?;
            }
        }
        Ok(last)
    }

    pub(super) fn branch_on_result(
        &mut self,
        inst: &Instruction,
        block: BlockId,
    ) -> Result<InstId, Error> {
        if inst.result == kNoId
            || inst.next == kNoId
            || !self.out_.exceptions.is_null()
            || self.uses_[inst.result as usize] != 1
            || !(inst.r#type.is_integer() || inst.r#type.is_pointer())
            || storage_bytes(inst.r#type) > 8
        {
            return Ok(kNoId);
        }
        let index = self.call_layout_index(inst);
        let layout = &self.calls_[index];
        if layout.saved_args != 0 || layout.saved_simd != 0 || layout.tail {
            return Ok(kNoId);
        }
        let next = &self.body_.instructions[inst.next as usize];
        let masked = next.op == Opcode::Binary
            && next.sub == BinaryOp::And.0
            && next.r#type == inst.r#type
            && next.ops[0] == Value::temp(inst.result)
            && next.ops[1].is(ValueKind::Integer)
            && self.body_.literals[next.ops[1].index as usize].low == 1
            && self.uses_[next.result as usize] == 1;
        let end = if masked { next.next } else { inst.next };
        if end == kNoId {
            return Ok(kNoId);
        }
        let branch = &self.body_.instructions[end as usize];
        if branch.op != Opcode::Branch
            || branch.ops[0] != Value::temp(if masked { next.result } else { inst.result })
        {
            return Ok(kNoId);
        }
        let bits = integer_bits(inst.r#type.kind());
        self.with_call_layout(index, |selector, layout| {
            selector.emit_call(inst, layout, true)
        })?;
        if masked || bits == 1 {
            let pc = self.out_.code.len() as u32;
            self.out_.emit(Op::AndImmW, 9, 0, 0, 0)?; // AND w9, w0, #1
            self.conditional_edges(block, branch, Op::CbzW, 9)?;
            vector::push(&mut self.bit_tests_, BitTest { pc, bit: 0 })?;
        } else if bits == 8 || bits == 16 {
            self.out_.emit(Op::Ubfm, 9, 0, 0, (bits - 1) << 10)?;
            self.conditional_edges(block, branch, Op::CbzW, 9)?;
        } else {
            self.conditional_edges(
                block,
                branch,
                if bits == 32 { Op::CbzW } else { Op::Cbz },
                0,
            )?;
        }
        Ok(end)
    }

    pub(super) fn call(&mut self, inst: &Instruction) -> Result<(), Error> {
        let index = self.call_layout_index(inst);
        self.with_call_layout(index, |selector, layout| {
            let simd_transfer = |selector: &mut Self, store| -> Result<(), BadAlloc> {
                let mut mask = layout.saved_simd;
                while mask != 0 {
                    let reg = mask.trailing_zeros();
                    selector.fp_stack_access(
                        store,
                        reg,
                        selector.simd_call_spills_[reg as usize],
                        false,
                    )?;
                    mask &= mask - 1;
                }
                Ok(())
            };
            simd_transfer(selector, true)?;
            let mut mask = u32::from(layout.saved_args);
            while mask != 0 {
                let reg = mask.trailing_zeros();
                selector.access(
                    true,
                    reg,
                    selector.frame_base(),
                    selector.argument_spills_[reg as usize],
                    8,
                )?;
                mask &= mask - 1;
            }
            selector.emit_call(inst, layout, false)?;
            if layout.tail {
                return Ok(());
            }
            simd_transfer(selector, false)?;
            let mut mask = u32::from(layout.saved_args);
            while mask != 0 {
                let reg = mask.trailing_zeros();
                selector.access(
                    false,
                    reg,
                    selector.frame_base(),
                    selector.argument_spills_[reg as usize],
                    8,
                )?;
                mask &= mask - 1;
            }
            Ok(())
        })
    }

    fn emit_call(
        &mut self,
        inst: &Instruction,
        layout: &CallLayout,
        projected: bool,
    ) -> Result<(), Error> {
        if layout.parallel {
            self.pass_parallel(inst, layout)?;
        } else {
            for (i, arg) in layout.args.iter().enumerate() {
                match layout.source(self.body_, inst, i) {
                    Source::Operand(src) => {
                        self.pass(arg, src, layout.types[i], layout.copies[i])?;
                    }
                    Source::Constant(bits) if arg.bank == Bank::Stack => {
                        self.constant(10, bits)?;
                        self.access(true, 10, 31, arg.first, 8)?;
                    }
                    Source::Constant(bits) => self.constant(arg.first, bits)?,
                }
            }
        }
        if layout.tail {
            if inst.sub == kTailCall {
                let reg = self.operand_register(inst.ops[0], self.program_.pointer_type(), 17)?;
                self.r#move(17, reg)?;
                self.finish(kNoId, 17)?;
            } else {
                self.finish(inst.ops[0].index, 31)?;
            }
            return Ok(());
        }
        let callee = self
            .program_
            .call_signature(inst)
            .expect("planned call has a signature");
        let ret = classify(inst.r#type, callee.boundary.result_shape)?;
        if ret.indirect {
            self.home_address(8, inst.result)?;
        }
        if let Some(convert) = layout.convert {
            self.out_.emit(convert, 0, 0, 0, 0)?;
        } else {
            if inst.ops[0].kind == ValueKind::Symbol {
                self.out_
                    .reference(Op::Bl, Fixup::Call, inst.ops[0].index, 0, 0)?;
            } else {
                let reg = self.operand_register(inst.ops[0], self.program_.pointer_type(), 10)?;
                self.out_.emit(Op::Blr, 0, reg, 0, 0)?;
            }
            self.record_call(inst)?;
        }
        if let Some(words) = self.words_.received(inst.result) {
            return self.receive(words, &ret);
        }
        if projected
            || inst.result == kNoId
            || ret.indirect
            || (self.level_ != 0 && self.uses_[inst.result as usize] == 0)
        {
            return Ok(());
        }
        if inst.r#type.kind() == TypeKind::V128 {
            self.save_vector(0, inst.result)?;
        } else if memory_value(inst.r#type) {
            let slot = if self.call_result_slots_.is_empty() {
                kNoId
            } else {
                self.call_result_slots_[inst.result as usize]
            };
            self.transfer(
                false,
                &ret,
                if slot == kNoId {
                    Value::temp(inst.result)
                } else {
                    Value::slot(slot)
                },
                inst.r#type,
            )?;
        } else if ret.bank == Bank::Simd {
            self.save_fp(0, inst.result)?;
        } else {
            let kind = inst.r#type.kind();
            let mut normalized = false;
            if self.level_ != 0
                && inst.ops[0].is(ValueKind::Symbol)
                && inst.r#type.is_integer()
                && integer_bits(kind) <= 32
                && (!self.named_.darwin || is_unsigned(kind) || integer_bits(kind) == 32)
            {
                let callee = &self.program_.symbols[inst.ops[0].index as usize];
                if callee.kind == SymbolKind::FunctionDefinition
                    && callee.metadata.facts.binding == SBM_INTERNAL
                {
                    let definition = &self.program_.functions[callee.detail as usize];
                    normalized = self.program_.signatures[definition.signature as usize].result
                        == inst.r#type;
                }
            }
            self.save(0, inst.result, normalized)?;
        }
        Ok(())
    }

    fn call_layout_index(&self, inst: &Instruction) -> usize {
        let address = std::ptr::from_ref(inst).addr();
        let index = address.wrapping_sub(self.body_.instructions.as_ptr().addr())
            / std::mem::size_of::<Instruction>();
        self.call_indices_[index] as usize
    }

    fn with_call_layout<T>(
        &mut self,
        index: usize,
        emit: impl FnOnce(&mut Self, &CallLayout) -> Result<T, Error>,
    ) -> Result<T, Error> {
        // The emission paths only read this layout and never access calls_.
        // Keep its allocation live while mutably borrowing the other fields.
        let calls = std::mem::take(&mut self.calls_);
        let result = emit(self, &calls[index]);
        self.calls_ = calls;
        result
    }

    pub(super) fn epilogue(&mut self, inst: &Instruction) -> Result<(), Error> {
        let r#type = self.signature_.result;
        if r#type.kind() == TypeKind::V128 {
            let reg = self.vector_value(inst.ops[0], 16)?;
            self.vector_move(0, reg)?;
        } else if r#type.kind() == TypeKind::I128 {
            self.pair(inst.ops[0], 0, 1)?;
        } else if memory_value(r#type) {
            if self.result_.indirect {
                if !inst.ops[0].is(ValueKind::Slot) || inst.ops[0].index != self.result_slot_ {
                    self.result_address(10)?;
                    self.copy_value(10, inst.ops[0], r#type)?;
                }
            } else if inst.ops[0].is(ValueKind::Slot)
                && !self.object_words_.is_empty()
                && self.object_words_[inst.ops[0].index as usize] != 0
            {
                let first = u32::from(self.object_words_[inst.ops[0].index as usize]);
                self.r#move(0, first)?;
                self.r#move(1, first + 1)?;
            } else {
                let result = self.result_;
                self.transfer(true, &result, inst.ops[0], r#type)?;
            }
        } else if r#type.is_float() {
            let reg = self.fp_operand(inst.ops[0], r#type, 16)?;
            self.vector_move(0, reg)?;
        } else if r#type.kind() != TypeKind::Void {
            self.value(0, inst.ops[0], r#type)?;
            if self.named_.darwin && r#type.is_integer() && integer_bits(r#type.kind()) < 32 {
                self.extend(
                    0,
                    integer_bits(r#type.kind()),
                    !is_unsigned(r#type.kind()) && r#type.kind() != TypeKind::I1,
                )?;
            }
        }
        self.finish(kNoId, 31)
    }

    pub(super) fn load_returns_directly(&self, load: &Instruction) -> bool {
        if self.level_ < 3
            || self.result_.indirect
            || !load.r#type.is_object()
            || load.op != Opcode::Load
            || (load.flags & IF_VOLATILE.0) != 0
            || load.next == kNoId
            || self.uses_[load.result as usize] != 1
        {
            return false;
        }
        let ret = &self.body_.instructions[load.next as usize];
        ret.op == Opcode::Return
            && ret.r#type == load.r#type
            && ret.ops[0] == Value::temp(load.result)
    }

    pub(super) fn finish(&mut self, tail: SymbolId, indirect: u32) -> Result<(), Error> {
        let first_event = self.out_.frame_events.len() as u32;
        if self.frame_ != 0 {
            self.out_.frame_rule(FrameRule::RememberState, 0, 0)?;
        }
        if self.dynamic_stack_ {
            self.out_.emit(Op::AddI, 31, 28, 0, 0)?;
            self.out_.frame_rule(FrameRule::Register, 31, 0)?;
        }
        self.saved_registers(false)?;
        if self.tls_vectors_ != kNoId {
            self.base_address(16, 31, self.tls_vectors_, 1)?;
            for v in 0..32 {
                self.out_.emit(Op::LdrD, v, 16, 0, v << 10)?;
            }
        }
        self.stack_adjust(false)?;
        if indirect != 31 {
            self.out_.emit(Op::Br, 0, indirect, 0, 0)?;
        } else if tail == kNoId {
            self.out_.emit(Op::Ret, 0, 30, 0, 0)?;
        } else {
            self.out_.reference(Op::B, Fixup::Jump, tail, 0, 0)?;
        }
        if self.frame_ != 0 {
            self.out_.frame_rule(FrameRule::RestoreState, 0, 0)?;
            vector::push(
                &mut self.frame_code_.epilogues,
                Epilogue {
                    first_event,
                    end_event: self.out_.frame_events.len() as u32,
                },
            )?;
        }
        Ok(())
    }
}
