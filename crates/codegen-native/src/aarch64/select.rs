use super::aarch64_abi_h::memory_value;
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{BlockId, Instruction, Value, convert_source_type, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{
    BinaryOp, ConvertOp, Opcode, Type, TypeKind, ValueKind, integer_bits, is_conversion,
    is_unsigned, spelling_Opcode, storage_bytes,
};
use crate::compat::byte_string::ByteString;
use crate::compat::indexed::IndexSpace;

const result_reg: u32 = 9;
const left: u32 = 10;
const right: u32 = 11;
const WORD: Type = Type(TypeKind::I64.0 as u64);

fn zero_extended_from_narrower(body: &FunctionBody, value: Value, ty: Type) -> bool {
    if !value.is(ValueKind::Temp) {
        return false;
    }
    let Some(temp) = body.temps.get(value.index as usize) else {
        return false;
    };
    if temp.r#type != ty {
        return false;
    }
    let Some(def) = body.instructions.get(temp.def as usize) else {
        return false;
    };
    def.op == Opcode::Convert
        && def.r#type == ty
        && def.sub == ConvertOp::ZExt.0
        && integer_bits(convert_source_type(def).kind()) < integer_bits(ty.kind())
}

impl Selector<'_> {
    fn binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = BinaryOp(inst.sub);
        let bits = integer_bits(inst.r#type.kind());
        self.value(left, inst.ops[0], inst.r#type)?;
        self.value(right, inst.ops[1], inst.r#type)?;
        let div = op == BinaryOp::Div || op == BinaryOp::Mod;
        if div
            || matches!(
                op,
                BinaryOp::UDiv | BinaryOp::UMod | BinaryOp::Shr | BinaryOp::UShr
            )
        {
            self.extend(left, bits, div || op == BinaryOp::Shr)?;
            self.extend(right, bits, div)?;
        }
        const ops: [Op; 13] = [
            Op::Add,
            Op::Sub,
            Op::Mul,
            Op::SDiv,
            Op::SDiv,
            Op::UDiv,
            Op::UDiv,
            Op::And,
            Op::Orr,
            Op::Eor,
            Op::Lsl,
            Op::Asr,
            Op::Lsr,
        ];
        if let Some(&code) = ops.get(inst.sub as usize) {
            self.out_.emit(code, result_reg, left, right, 0)?;
        }
        if op == BinaryOp::Mod || op == BinaryOp::UMod {
            self.out_.emit(Op::Mul, result_reg, result_reg, right, 0)?;
            self.out_.emit(Op::Sub, result_reg, left, result_reg, 0)?;
        }
        Ok(())
    }

    pub(super) fn select(&mut self, inst: &Instruction, block: BlockId) -> Result<(), Error> {
        let ty = inst.r#type;
        if inst.result != kNoId
            && (self
                .remat_slots_
                .get(inst.result as usize)
                .is_some_and(|&s| s != kNoId)
                || self
                    .aliases_
                    .get(inst.result as usize)
                    .is_some_and(|&a| a != inst.result))
        {
            return Ok(());
        }
        if (ty.kind() == TypeKind::I128
            || (is_conversion(inst.op) && convert_source_type(inst).kind() == TypeKind::I128))
            && self.wide(inst)?
        {
            return Ok(());
        }
        if self.floating(inst) {
            return self.float_instruction(inst);
        }
        match inst.op {
            Opcode::Phi => return Ok(()),
            Opcode::Const | Opcode::Copy => {
                let vector = self
                    .vectors_
                    .get(inst.result as usize)
                    .copied()
                    .unwrap_or(kNoId);
                if vector != kNoId && ty.is_float() {
                    let reg = self.fp_operand(inst.ops[0], ty, vector)?;
                    return Ok(self.save_fp(reg, inst.result)?);
                }
                if ty.kind() == TypeKind::V128 {
                    let reg = self.vector_value(inst.ops[0], 16)?;
                    return self.save_vector(reg, inst.result);
                }
                if memory_value(ty) {
                    self.home_address(10, inst.result)?;
                    return self.copy_value(10, inst.ops[0], ty);
                }
                if self.level_ != 0 {
                    let reg = self
                        .registers_
                        .get(inst.result as usize)
                        .copied()
                        .unwrap_or(kNoId);
                    let dest = if reg == kNoId { result_reg } else { reg };
                    self.value(dest, inst.ops[0], ty)?;
                    return self.save(
                        dest,
                        inst.result,
                        inst.ops[0].is(ValueKind::Temp) || inst.ops[0].is(ValueKind::Integer),
                    );
                }
                self.value(result_reg, inst.ops[0], ty)?;
            }
            Opcode::Addr => {
                let reg = self
                    .registers_
                    .get(inst.result as usize)
                    .copied()
                    .unwrap_or(kNoId);
                let dest = if reg == kNoId { result_reg } else { reg };
                self.address(dest, inst.ops[0])?;
                return self.save(dest, inst.result, true);
            }
            Opcode::CopyObject => {
                if inst.ops[0].is(ValueKind::Temp)
                    && self
                        .call_result_slots_
                        .get(inst.ops[0].index as usize)
                        .is_some_and(|&s| s != kNoId)
                {
                    return Ok(());
                }
                let dst = self.address_register(inst.ops[1], 10)?;
                let src = self.address_register(inst.ops[0], 11)?;
                return if self.level_ != 0 && dst != src && inst.immediate > 32 {
                    self.copy_run(dst, src, inst.immediate as u64, false)
                } else {
                    self.copy_bytes(dst, src, inst.immediate as u64)
                };
            }
            Opcode::ZeroInit => {
                let dst = self.address_register(inst.ops[0], 10)?;
                return self.copy_bytes(dst, 31, inst.immediate as u64);
            }
            Opcode::Load => {
                if ty.kind() == TypeKind::V128 && self.vector_page_access(inst)? {
                    return Ok(());
                }
                if ty.kind() == TypeKind::V128 {
                    let base = self.address_register(inst.ops[0], 10)?;
                    let reg = self
                        .vectors_
                        .get(inst.result as usize)
                        .copied()
                        .unwrap_or(kNoId);
                    let dest = if reg == kNoId { 16 } else { reg };
                    self.out_.emit(Op::LdrQ, dest, base, 0, 0)?;
                    return self.save_vector(dest, inst.result);
                }
                if memory_value(ty) {
                    self.home_address(10, inst.result)?;
                    let source = self.address_register(inst.ops[0], 11)?;
                    return self.copy_bytes(10, source, storage_bytes(ty));
                }
                if self.level_ != 0 {
                    return self.scalar_access(inst, None);
                }
                self.address(left, inst.ops[0])?;
                self.access(false, result_reg, left, 0, storage_bytes(ty) as u32)?;
            }
            Opcode::Store => {
                if ty.kind() == TypeKind::V128 && self.vector_page_access(inst)? {
                    return Ok(());
                }
                if ty.kind() == TypeKind::V128 {
                    let base = self.address_register(inst.ops[1], 10)?;
                    let reg = self.vector_value(inst.ops[0], 16)?;
                    return Ok(self.out_.emit(Op::StrQ, reg, base, 0, 0)?);
                }
                if memory_value(ty) {
                    let dst = self.address_register(inst.ops[1], 10)?;
                    return self.copy_value(dst, inst.ops[0], ty);
                }
                if self.level_ != 0 {
                    return self.scalar_access(inst, None);
                }
                self.address(left, inst.ops[1])?;
                self.value(right, inst.ops[0], ty)?;
                return self.access(true, right, left, 0, storage_bytes(ty) as u32);
            }
            Opcode::Index => {
                self.address(left, inst.ops[0])?;
                let index = self.type_of(inst.ops[1], WORD);
                self.value(right, inst.ops[1], index)?;
                self.extend(
                    right,
                    integer_bits(index.kind()),
                    !is_unsigned(index.kind()) && index.kind() != TypeKind::I1,
                )?;
                let stride = storage_bytes(ty);
                if self.level_ != 0 && stride != 0 && stride & (stride - 1) == 0 {
                    let mut shift = 0;
                    while 1u64 << shift != stride {
                        shift += 1;
                    }
                    self.out_
                        .emit(Op::Add, result_reg, left, right, shift << 10)?;
                } else {
                    self.constant(result_reg, stride)?;
                    self.out_.emit(Op::Mul, result_reg, right, result_reg, 0)?;
                    self.out_.emit(Op::Add, result_reg, left, result_reg, 0)?;
                }
            }
            Opcode::Vector => return self.vector_instruction(inst),
            Opcode::Binary => {
                if self.level_ != 0 && self.simple_binary(inst)? {
                    return Ok(());
                }
                self.binary(inst)?;
            }
            Opcode::Compare => return self.compare(inst, false),
            Opcode::Convert => {
                let op = ConvertOp(inst.sub);
                let from = convert_source_type(inst);
                if !matches!(op, ConvertOp::SExt | ConvertOp::ZExt | ConvertOp::Trunc) {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"unsupported AArch64 conversion",
                    )?)?
                    .into());
                }
                let to_bits = integer_bits(ty.kind());
                if self.level_ != 0 && (op != ConvertOp::SExt || to_bits == 32 || to_bits == 64) {
                    let src = self.operand_register(inst.ops[0], from, left)?;
                    let reg = self
                        .registers_
                        .get(inst.result as usize)
                        .copied()
                        .unwrap_or(kNoId);
                    let dest = if reg == kNoId { result_reg } else { reg };
                    let bits = integer_bits(if op == ConvertOp::Trunc {
                        ty.kind()
                    } else {
                        from.kind()
                    });
                    let zero_extend = op == ConvertOp::ZExt
                        || (op == ConvertOp::SExt
                            && zero_extended_from_narrower(self.body_, inst.ops[0], from));
                    if (zero_extend
                        || (op == ConvertOp::Trunc
                            && self
                                .loose_
                                .get(inst.result as usize)
                                .is_some_and(|&v| v != 0)))
                        && inst.ops[0].is(ValueKind::Temp)
                        && !memory_value(from)
                    {
                        self.r#move(dest, src)?;
                    } else if bits == 32 && op != ConvertOp::SExt {
                        self.out_.emit(Op::OrrW, dest, 31, src, 0)?;
                    } else if bits != 0 && bits < 64 {
                        let code = if op == ConvertOp::SExt {
                            if to_bits == 32 { Op::SbfmW } else { Op::Sbfm }
                        } else {
                            Op::Ubfm
                        };
                        self.out_.emit(code, dest, src, 0, (bits - 1) << 10)?;
                    } else {
                        self.r#move(dest, src)?;
                    }
                    return self.save(dest, inst.result, true);
                }
                self.value(result_reg, inst.ops[0], from)?;
                self.extend(result_reg, integer_bits(from.kind()), op == ConvertOp::SExt)?;
            }
            Opcode::Unary => return self.integer_unary(inst),
            Opcode::Switch => return self.switch_edges(inst, block),
            Opcode::AtomicLoad
            | Opcode::AtomicStore
            | Opcode::AtomicAddFetch
            | Opcode::AtomicExchange
            | Opcode::AtomicCompareExchange
            | Opcode::AtomicThreadFence
            | Opcode::AtomicSignalFence => return self.atomic(inst),
            Opcode::Select => {
                if self.level_ != 0
                    && !memory_value(ty)
                    && !inst.ops[1].is(ValueKind::Symbol)
                    && !inst.ops[2].is(ValueKind::Symbol)
                {
                    let cond = self.condition_register(inst.ops[0], result_reg)?;
                    self.out_.emit(
                        if self.word_condition(inst.ops[0]) {
                            Op::SubsW
                        } else {
                            Op::Subs
                        },
                        31,
                        cond,
                        31,
                        0,
                    )?;
                    return self.choose(inst, 1);
                }
                let cond = self.condition_register(inst.ops[0], result_reg)?;
                self.r#move(result_reg, cond)?;
                self.value(left, inst.ops[1], ty)?;
                self.value(right, inst.ops[2], ty)?;
                self.out_.emit(Op::Subs, 31, result_reg, 31, 0)?;
                self.out_.emit(Op::Csel, result_reg, left, right, 1 << 12)?;
            }
            Opcode::EhTry
            | Opcode::EhCleanup
            | Opcode::EhCatch
            | Opcode::EhFilter
            | Opcode::EhEnd
            | Opcode::EhCatchAll => return Ok(()),
            Opcode::Exception | Opcode::ExceptionSelector => return self.exception_value(inst),
            Opcode::Resume => return self.resume(self.site(inst)),
            Opcode::IndirectJump => return self.indirect_jump(inst, block),
            Opcode::Jump => {
                return if self.site(inst) != 0 {
                    self.resume(self.site(inst))
                } else {
                    self.edge(block, inst.ops[0].index, true)
                };
            }
            Opcode::Branch => {
                let test = if self.word_condition(inst.ops[0]) {
                    Op::CbzW
                } else {
                    Op::Cbz
                };
                let cond = self.condition_register(inst.ops[0], left)?;
                return self.conditional_edges(block, inst, test, cond);
            }
            Opcode::StackAlloc => return self.stack_alloc(inst),
            Opcode::StackSave => self.out_.emit(Op::AddI, result_reg, 31, 0, 0)?,
            Opcode::StackRestore => {
                self.value(left, inst.ops[0], self.program_.pointer_type())?;
                return Ok(self.out_.emit(Op::AddI, 31, left, 0, 0)?);
            }
            Opcode::Asm => return self.inline_assembly(inst),
            Opcode::FrameAddress => self.r#move(result_reg, 29)?,
            Opcode::VaStart => return self.emit_va_start(inst),
            Opcode::VaArg => return self.emit_va_arg(inst),
            Opcode::Call => return self.call(inst),
            Opcode::Return => return self.epilogue(inst),
            Opcode::Unreachable => return Ok(self.out_.emit(Op::Brk, 0, 0, 0, 0)?),
            _ => {
                let message = ByteString::concat(
                    b"unsupported AArch64 instruction: ",
                    spelling_Opcode(inst.op).to_bytes(),
                )?;
                return Err(AArch64Error::new(&message)?.into());
            }
        }
        self.save(result_reg, inst.result, false)
    }
}

use super::aarch64_abi_h::{Argument, Arguments, Bank};
use super::aarch64_mir_h::{
    Fixup, FrameRule, conditional_compares, copy_short_tests, drop_repeated_compares,
    fold_bit_tests, orient_branches, pack_tables, relax_branches, return_directly,
    share_edge_moves, simplify_branches,
};
use super::aarch64_pairs_cpp::{orders_memory, pair_accesses};
use super::aarch64_reloads_cpp::forward_reloads;
use super::aarch64_selector_h::EntryGuard;
use super::aarch64_shrink_wrap_h::shrink_wrap;
use super::function_ir_cpp::build_cfg_light_with_no_eh;
use super::function_ir_h::Cfg;
use super::ir_symbol_model_h::PPM_INDIRECT_RESULT;
use super::lowir_model_h::IF_VOLATILE;
use super::lowir_types_h::{ComparePredicate, UnaryOp};

impl Selector<'_> {
    fn incoming_scalar(&self, param: Value) -> Result<u32, Error> {
        if !param.is(ValueKind::Temp) || param.index >= self.body_.parameter_count {
            return Ok(kNoId);
        }
        let first = self.signature_.first_parameter as usize;
        let Some(params) = self
            .program_
            .parameters
            .as_vec()
            .get(first..=first + param.index as usize)
        else {
            return Ok(kNoId);
        };
        let mut args = Arguments::new(self.named_.darwin);
        for (i, p) in params.iter().enumerate() {
            if p.metadata.pass == PPM_INDIRECT_RESULT {
                return Ok(kNoId);
            }
            let arg = args.next(p.r#type, p.metadata.shape, false)?;
            if i == param.index as usize
                && arg.bank == Bank::General
                && !memory_value(p.r#type)
                && (p.r#type.is_integer() || p.r#type.is_pointer())
            {
                return Ok(arg.first);
            }
        }
        Ok(kNoId)
    }

    fn entry_guard(&self, entry: BlockId, guard: &mut EntryGuard) -> Result<bool, Error> {
        let Some(bb) = self.body_.blocks.get(entry as usize) else {
            return Ok(false);
        };
        let instructions = &self.body_.instructions;
        let Some(branch) = instructions.get(bb.last as usize) else {
            return Ok(false);
        };
        if branch.op != Opcode::Branch || !branch.ops[0].is(ValueKind::Temp) {
            return Ok(false);
        }
        let mut id = bb.first;
        let mut expected = Value::none();
        if let Some(index) = instructions.get(id as usize)
            && index.op == Opcode::Index
        {
            if self.uses_.get(index.result as usize).copied() != Some(1)
                || !index.ops[1].is(ValueKind::Integer)
            {
                return Ok(false);
            }
            let stride = storage_bytes(index.r#type);
            let Some(count_lit) = self.body_.literals.get(index.ops[1].index as usize) else {
                return Ok(false);
            };
            let count = count_lit.low;
            if stride == 0 || count > 32760 / stride {
                return Ok(false);
            }
            guard.offset = (count * stride) as u32;
            guard.reg = self.incoming_scalar(index.ops[0])?;
            expected = Value::temp(index.result);
            id = index.next;
        }
        if let Some(load) = instructions.get(id as usize)
            && load.op == Opcode::Load
        {
            if (!load.r#type.is_integer() && !load.r#type.is_pointer())
                || load.flags & IF_VOLATILE.0 != 0
                || self.uses_.get(load.result as usize).copied() != Some(1)
            {
                return Ok(false);
            }
            if expected.is(ValueKind::None) {
                guard.reg = self.incoming_scalar(load.ops[0])?;
            } else if expected != load.ops[0] {
                return Ok(false);
            }
            guard.bytes = storage_bytes(load.r#type) as u32;
            if guard.bytes == 0
                || guard.bytes > 8
                || load.r#type.kind() == TypeKind::I1
                || !guard.offset.is_multiple_of(guard.bytes)
                || guard.offset / guard.bytes >= 4096
            {
                return Ok(false);
            }
            expected = Value::temp(load.result);
            id = load.next;
        } else if !expected.is(ValueKind::None) {
            return Ok(false);
        }
        let Some(last) = instructions.get(id as usize) else {
            return Ok(false);
        };
        let compared = last.op == Opcode::Compare;
        let tested = if compared { last.ops[0] } else { branch.ops[0] };
        if !tested.is(ValueKind::Temp) {
            return Ok(false);
        }
        if expected.is(ValueKind::None) {
            guard.reg = self.incoming_scalar(tested)?;
        } else if tested != expected {
            return Ok(false);
        }
        let Some(tested_temp) = self.body_.temps.get(tested.index as usize) else {
            return Ok(false);
        };
        let ty = tested_temp.r#type;
        guard.bits = integer_bits(ty.kind());
        if guard.reg == kNoId || (guard.bytes == 0 && guard.bits != 0 && guard.bits < 32) {
            return Ok(false);
        }
        if !compared {
            return Ok(id == bb.last);
        }
        if last.next != bb.last
            || self.uses_.get(last.result as usize).copied() != Some(1)
            || Value::temp(last.result) != branch.ops[0]
            || last.r#type != ty
            || !last.ops[1].is(ValueKind::Integer)
            || (last.sub != ComparePredicate::Eq.0 && last.sub != ComparePredicate::Ne.0)
        {
            return Ok(false);
        }
        let mask = if guard.bits == 0 || guard.bits == 64 {
            !0
        } else {
            (1u64 << guard.bits) - 1
        };
        let Some(lit) = self.body_.literals.get(last.ops[1].index as usize) else {
            return Ok(false);
        };
        let literal = lit.low & mask;
        if literal > 4095 {
            return Ok(false);
        }
        guard.literal = literal as u32;
        guard.equal = last.sub == ComparePredicate::Eq.0;
        Ok(true)
    }

    fn early_return(&mut self) -> Result<BlockId, Error> {
        if self.level_ < 2
            || self.named_.darwin
            || self.frame_ == 0
            || !self.out_.exceptions.is_null()
            || !self.body_.code_labels.is_empty()
            || self
                .program_
                .symbols
                .get(self.symbol_ as usize)
                .is_some_and(|s| s.metadata.tls_for != kNoId)
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let Some(&entry) = body.layout.first() else {
            return Ok(kNoId);
        };
        let mut guard = EntryGuard {
            reg: kNoId,
            bytes: 0,
            offset: 0,
            bits: 0,
            literal: 0,
            equal: false,
        };
        if !self.entry_guard(entry, &mut guard)? {
            return Ok(kNoId);
        }
        let Some(entry_blk) = body.blocks.get(entry as usize) else {
            return Ok(kNoId);
        };
        let Some(branch) = body.instructions.get(entry_blk.last as usize) else {
            return Ok(kNoId);
        };
        for side in 1..=2 {
            let (fast, slow) = (branch.ops[side].index, branch.ops[3 - side].index);
            let Some(b) = body.blocks.get(fast as usize) else {
                continue;
            };
            if b.first != b.last || b.last == kNoId || fast == slow {
                continue;
            }
            let Some(ret) = body.instructions.get(b.last as usize) else {
                continue;
            };
            let ty = self.signature_.result;
            let width = integer_bits(ty.kind());
            if ret.op != Opcode::Return
                || !(ty.is_void() || ty.is_pointer() || (width != 0 && width <= 64))
            {
                continue;
            }
            let value = ret.ops[0];
            let returned = self.incoming_scalar(value)?;
            if !ty.is_void()
                && !value.is(ValueKind::Integer)
                && (returned == kNoId
                    || body
                        .temps
                        .get(value.index as usize)
                        .is_none_or(|t| ty != t.r#type)
                    || (width != 0 && width < 32))
            {
                continue;
            }
            let mut cfg = Cfg::default();
            build_cfg_light_with_no_eh(self.program_, body, &mut cfg, true)?;
            if cfg.pred_count(entry) != 0 {
                return Ok(kNoId);
            }
            let skip = self.out_.labels.len() as u32;
            crate::compat::vector::push(&mut self.out_.labels, kNoId)?;
            let reg = if guard.bytes != 0 { 9 } else { guard.reg };
            if guard.bytes != 0 {
                self.access(false, reg, guard.reg, guard.offset, guard.bytes)?;
            }
            let nonzero = (side == 2) != guard.equal;
            let word = guard.bits != 0 && guard.bits <= 32;
            if guard.literal != 0 {
                self.out_.emit(
                    if word { Op::SubsIW } else { Op::SubsIX },
                    31,
                    reg,
                    0,
                    guard.literal << 10,
                )?;
                self.out_
                    .reference(Op::BCond, Fixup::Block, skip, u32::from(nonzero), 0)?;
            } else {
                let op = if nonzero {
                    if word { Op::CbnzW } else { Op::Cbnz }
                } else if word {
                    Op::CbzW
                } else {
                    Op::Cbz
                };
                self.out_.reference(op, Fixup::Block, skip, reg, 0)?;
            }
            if !ty.is_void() {
                if value.is(ValueKind::Integer) {
                    let mask = if width != 0 && width < 64 {
                        (1u64 << width) - 1
                    } else {
                        !0
                    };
                    if let Some(lit) = body.literals.get(value.index as usize) {
                        self.constant(0, lit.low & mask)?;
                    }
                } else if width == 32 {
                    self.out_.emit(Op::OrrW, 0, 31, returned, 0)?;
                } else {
                    self.r#move(0, returned)?;
                }
            }
            self.out_.emit(Op::Ret, 0, 30, 0, 0)?;
            self.out_.bind(skip);
            return Ok(slow);
        }
        Ok(kNoId)
    }

    pub fn run(&mut self) -> Result<(), Error> {
        self.plan()?;
        self.find_loose_values()?;
        self.find_chosen_increments()?;
        let slow_entry = if self.minimize_size_ || self.assembly_unavailable_ != 0 {
            kNoId
        } else {
            self.early_return()?
        };
        self.stack_adjust(true)?;
        if self.tls_vectors_ != kNoId {
            self.base_address(16, 31, self.tls_vectors_, 1)?;
            for v in 0..32 {
                self.out_.emit(Op::StrD, v, 16, 0, v << 10)?;
            }
        }
        self.saved_registers(true)?;
        if self.frame_pointer_ != kNoId {
            self.base_address(29, 31, self.frame_pointer_, 1)?;
        }
        if self.dynamic_stack_ {
            self.out_.emit(Op::AddI, 28, 31, 0, 0)?;
            self.out_.frame_rule(FrameRule::Register, 28, 0)?;
        }
        self.frame_code_.prologue_end = self.out_.code.len() as u32;
        self.frame_code_.prologue_events = self.out_.frame_events.len() as u32;
        if self.result_.indirect {
            self.frame_code_.incoming |= 1 << 8;
        }
        if self.result_.bank == Bank::General && !self.result_.indirect {
            self.frame_code_.returned = ((1 << self.result_.pieces) - 1) << self.result_.first;
        }
        if self.result_reg_ != kNoId {
            self.r#move(self.result_reg_, 8)?;
        } else if self.result_pointer_ != kNoId {
            self.access(true, 8, self.frame_base(), self.result_pointer_, 8)?;
        }
        self.save_variadic_registers()?;
        let body = self.body_;
        let first_param = self.signature_.first_parameter as usize;
        if let Some(params) = self
            .program_
            .parameters
            .as_vec()
            .get(first_param..first_param + body.parameter_count as usize)
        {
            for (i, param) in params.iter().enumerate() {
                let arg = if param.metadata.pass == PPM_INDIRECT_RESULT {
                    Argument {
                        bank: Bank::General,
                        first: 8,
                        pieces: 1,
                        piece_bytes: 8,
                        indirect: false,
                    }
                } else {
                    self.named_
                        .next(param.r#type, param.metadata.shape, false)?
                };
                if arg.bank == Bank::General {
                    self.frame_code_.incoming |= ((1 << arg.pieces) - 1) << arg.first;
                }
                self.parameter(i as u32, &arg)?;
            }
        }
        let placed = self.order_blocks()?;
        let layout = if placed.is_empty() {
            &body.layout
        } else {
            &placed
        };
        let mut elided = 0;
        self.plan_forwarding(layout)?;
        let entry_block = body.layout.first().copied().unwrap_or(kNoId);
        IndexSpace::with2(
            body.blocks.len(),
            body.instructions.len(),
            |blks, insts| -> Result<(), Error> {
                let body_blocks = blks.slice(&body.blocks);
                let body_insts = insts.slice(&body.instructions);
                for (index, &block) in layout.iter().enumerate() {
                    if self
                        .forwarded_
                        .get(block as usize)
                        .is_some_and(|&f| f != kNoId)
                    {
                        continue;
                    }
                    if !self.deferred_edges_.is_empty()
                        && let Some(last_code) = self.out_.code.last()
                        && matches!(last_code.op, Op::B | Op::Ret | Op::Br | Op::Brk)
                    {
                        self.flush_deferred_edges()?;
                    }
                    self.fallthrough_ = if self.level_ != 0 {
                        self.next_emitted(layout, index)
                    } else {
                        kNoId
                    };
                    if let Some(exceptions) = self.out_.exceptions.get() {
                        if self.fallthrough_ != kNoId
                            && let Some(&next_u32) =
                                exceptions.layout_of.get(self.fallthrough_ as usize)
                        {
                            let next = next_u32 as usize;
                            if exceptions
                                .analysis
                                .blocks()
                                .get(next)
                                .is_some_and(|b| !b.reachable)
                                || exceptions
                                    .analysis
                                    .eh_landing_index_
                                    .get(next)
                                    .is_some_and(|&idx| idx != kNoId)
                            {
                                self.fallthrough_ = kNoId;
                            }
                        }
                        if exceptions
                            .layout_of
                            .get(block as usize)
                            .and_then(|&idx| exceptions.analysis.blocks().get(idx as usize))
                            .is_some_and(|b| !b.reachable)
                        {
                            continue;
                        }
                        self.landing(block)?;
                    }
                    self.out_.bind(block);
                    self.entry_moves(block)?;
                    self.build_held_constants(block)?;
                    if slow_entry != kNoId && block == entry_block {
                        self.edge(block, slow_entry, true)?;
                        continue;
                    }
                    let Some(blk_idx) = blks.get(block) else {
                        continue;
                    };
                    let i = body_blocks[blk_idx].first;
                    elided =
                        self.select_block_instructions(block, i, elided, insts, &body_insts)?;
                }
                Ok(())
            },
        )?;
        self.flush_deferred_edges()?;
        self.bind_forwarded();
        self.assembly_pads()?;
        if self.level_ != 0 && body.code_labels.is_empty() && self.assembly_unavailable_ == 0 {
            let base = self.frame_base();
            forward_reloads(
                self.out_,
                self.frame_code_.prologue_end,
                base,
                &self.spill_homes_,
                &mut self.bit_tests_,
                self.named_.darwin,
            )?;
        }
        if self.level_ != 0
            && !self.named_.darwin
            && body.code_labels.is_empty()
            && self.assembly_unavailable_ == 0
        {
            pair_accesses(
                self.out_,
                self.frame_code_.prologue_end,
                &mut self.bit_tests_,
                orders_memory(body),
            )?;
        }
        if self.level_ != 0
            && !self.dynamic_stack_
            && body.code_labels.is_empty()
            && self.assembly_unavailable_ == 0
        {
            share_edge_moves(self.out_, &mut self.bit_tests_)?;
        }
        if !self.bit_tests_.is_empty() {
            fold_bit_tests(self.out_, &self.bit_tests_)?;
        }
        if self.level_ != 0
            && !self.minimize_size_
            && self.frame_ != 0
            && slow_entry == kNoId
            && !self.named_.darwin
            && self.out_.exceptions.is_null()
            && !self.dynamic_stack_
            && self.frame_pointer_ == kNoId
            && self.variadic_area_ == kNoId
            && self.tls_vectors_ == kNoId
            && self.assembly_unavailable_ == 0
            && body.code_labels.is_empty()
            && self
                .program_
                .symbols
                .get(self.symbol_ as usize)
                .is_some_and(|s| s.metadata.tls_for == kNoId)
        {
            shrink_wrap(self.out_, &self.frame_code_)?;
        }
        if self.level_ >= 2 && !self.dynamic_stack_ && body.code_labels.is_empty() {
            copy_short_tests(self.out_)?;
            simplify_branches(self.out_)?;
            orient_branches(self.out_, &self.branch_estimates_)?;
            conditional_compares(self.out_, &self.block_frequency_)?;
            return_directly(self.out_)?;
            drop_repeated_compares(self.out_)?;
        }
        relax_branches(self.out_)?;
        pack_tables(self.out_)?;
        Ok(())
    }

    fn select_block_instructions<'i>(
        &mut self,
        block: u32,
        mut i: u32,
        mut elided: usize,
        insts: IndexSpace<'i>,
        body_insts: &crate::compat::indexed::DenseSlice<'i, '_, Instruction>,
    ) -> Result<usize, Error> {
        while let Some(ii) = insts.next_link(i) {
            let id = ii.raw();
            let inst = &body_insts[ii];
            i = inst.next;
            if self.entry_elided_.get(elided) == Some(&id) {
                elided += 1;
                continue;
            }
            if self.unused_.get(id as usize) == Some(&true) || self.words_.elided(ii.usize()) {
                continue;
            }
            if self
                .word_accesses_
                .get(id as usize)
                .is_some_and(|&w| w != 0)
                && self.register_access(inst)?
            {
                continue;
            }
            if self.level_ != 0
                && ((inst.op == Opcode::Binary && inst.r#type.is_integer())
                    || inst.op == Opcode::Compare)
                && (self.uses_.get(inst.result as usize).copied() == Some(0)
                    || self
                        .increments_
                        .get(inst.result as usize)
                        .is_some_and(|&v| v != 0))
            {
                continue;
            }
            if inst.op == Opcode::Call
                && self
                    .call_indices_
                    .get(id as usize)
                    .and_then(|&ci| self.calls_.get(ci as usize))
                    .is_some_and(|c| c.tail)
            {
                self.call(inst)?;
                i = insts
                    .next_link(inst.next)
                    .map_or(kNoId, |idx| body_insts[idx].next);
                continue;
            }
            if self.level_ != 0 && inst.op == Opcode::Call {
                let last = if inst.r#type.is_object() {
                    self.projected_call(inst)?
                } else {
                    self.branch_on_result(inst, block)?
                };
                if let Some(last_idx) = insts.next_link(last) {
                    i = body_insts[last_idx].next;
                    continue;
                }
            }
            if self.level_ != 0
                && ((inst.op == Opcode::Unary && inst.sub == UnaryOp::BitNot.0)
                    || (inst.op == Opcode::Binary && inst.sub == BinaryOp::Mul.0))
            {
                let last = self.arithmetic_operand(inst)?;
                if let Some(last_idx) = insts.next_link(last) {
                    i = body_insts[last_idx].next;
                    continue;
                }
            }
            if self.level_ != 0
                && (inst.op == Opcode::Copy
                    || (inst.op == Opcode::Binary && inst.r#type.is_float()))
            {
                let last = self.magnitude(inst)?;
                if let Some(last_idx) = insts.next_link(last) {
                    i = body_insts[last_idx].next;
                    continue;
                }
            }
            if self.level_ != 0
                && matches!(
                    inst.op,
                    Opcode::Index | Opcode::Binary | Opcode::Convert | Opcode::Addr
                )
            {
                let mut last = if inst.op != Opcode::Convert {
                    self.address_sequence(id)?
                } else if inst.r#type.kind() == TypeKind::I128 {
                    self.wide_high_product(inst)?
                } else {
                    self.truncated_operand(inst, block)?
                };
                if last == kNoId
                    && inst.op == Opcode::Convert
                    && inst.r#type.kind() == TypeKind::I64
                {
                    last = self.address_sequence(id)?;
                }
                if last == kNoId
                    && inst.op == Opcode::Convert
                    && inst.r#type.kind() == TypeKind::I64
                {
                    last = self.widening_product(inst)?;
                }
                if last == kNoId && inst.op == Opcode::Binary {
                    last = self.bitfield(inst)?;
                }
                if last == kNoId && inst.op == Opcode::Binary {
                    let op = BinaryOp(inst.sub);
                    last = if op == BinaryOp::And {
                        self.bit_branch(inst, block, None)?
                    } else if op == BinaryOp::Sub {
                        self.narrow_range_branch(inst, block)?
                    } else if op != BinaryOp::Add {
                        self.shifted_operand(inst, block)?
                    } else {
                        kNoId
                    };
                }
                if let Some(last_idx) = insts.next_link(last) {
                    i = body_insts[last_idx].next;
                    continue;
                }
            }
            if self.level_ != 0 && matches!(inst.op, Opcode::Load | Opcode::Store | Opcode::Vector)
            {
                if inst.op == Opcode::Load && self.load_returns_directly(inst) {
                    let result = self.result_;
                    self.transfer(true, &result, inst.ops[0], inst.r#type)?;
                    self.finish(kNoId, 31)?;
                    i = insts
                        .next_link(inst.next)
                        .map_or(kNoId, |idx| body_insts[idx].next);
                    continue;
                }
                let mut last = if inst.op == Opcode::Vector {
                    self.vector_combination(inst)?
                } else {
                    self.paired_access(inst)?
                };
                if last == kNoId && inst.op == Opcode::Load && !memory_value(inst.r#type) {
                    last = self.signed_access(inst)?;
                }
                if last == kNoId && inst.op == Opcode::Load {
                    last = self.vector_load(inst)?;
                }
                if let Some(last_idx) = insts.next_link(last) {
                    i = body_insts[last_idx].next;
                    continue;
                }
            }
            if self.level_ != 0 && inst.op == Opcode::Compare {
                let fp = inst.r#type.is_float();
                let mut last = if !fp {
                    self.compare_select_pair(inst)?
                } else {
                    kNoId
                };
                if !fp && last == kNoId {
                    last = self.compare_pair(inst, block)?;
                }
                if last == kNoId {
                    last = self.compare_before_increment(inst, block)?;
                }
                if !fp && last == kNoId {
                    last = self.added_condition(inst)?;
                }
                if let Some(last_idx) = insts.next_link(last) {
                    i = body_insts[last_idx].next;
                    continue;
                }
                if if fp {
                    self.float_consumer(inst, block)?
                } else {
                    self.compare_consumer(inst, block, false)?
                } {
                    i = insts
                        .next_link(inst.next)
                        .map_or(kNoId, |idx| body_insts[idx].next);
                    continue;
                }
            }
            self.select(inst, block)?;
        }

        Ok(elided)
    }
}
