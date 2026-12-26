use super::aarch64_abi_h::memory_value;
use super::aarch64_mir_h::{Fixup, Function, Op};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::ir_symbol_model_h::{GSM_THREAD_LOCAL, SBM_INTERNAL, SBM_WEAK};
use super::lowir_instruction_h::{
    InstId, Instruction, SymbolId, Value, convert_source_type, kNoId,
};
use super::lowir_program_h::{FunctionBody, SymbolKind};
use super::lowir_types_h::{
    BinaryOp, ConvertOp, IF_VOLATILE, Opcode, Type, TypeKind, ValueKind, data_alignment,
    integer_bits, is_unsigned, storage_bytes,
};
use super::machine_global_data_h::global_size;
use crate::compat::BadAlloc;

fn power_of_two(n: u64) -> bool {
    n != 0 && n & (n - 1) == 0
}

// A field projection may be indexed in bytes or in element units.
fn following_field(body: &FunctionBody, step: &Instruction, bytes: u64) -> bool {
    let scale = storage_bytes(step.r#type);
    step.ops[1].is(ValueKind::Integer)
        && scale != 0
        && bytes.is_multiple_of(scale)
        && body.literals[step.ops[1].index as usize].low == bytes / scale
}

// Find the following sign extension when it is the load's only reader.
fn signed_extension<'a>(
    body: &'a FunctionBody,
    load: &Instruction,
    uses: u32,
) -> Option<&'a Instruction> {
    let bits = integer_bits(load.r#type.kind());
    if (bits != 8 && bits != 16 && bits != 32) || uses != 1 || load.next == kNoId {
        return None;
    }
    let next = &body.instructions[load.next as usize];
    let to = integer_bits(next.r#type.kind());
    if next.op != Opcode::Convert
        || next.sub != ConvertOp::SExt.0
        || next.ops[0] != Value::temp(load.result)
        || convert_source_type(next) != load.r#type
        || (to != 64 && (to != 32 || bits == 32))
    {
        return None;
    }
    Some(next)
}

enum Offset {
    Scaled,
    Unscaled,
    Register,
}

// LDRSB, LDRSH or LDRSW into a W or X register.
fn signed_load(bytes: u32, to: u32, form: Offset) -> Op {
    const OPS: [[Op; 5]; 3] = [
        [Op::LdrSBW, Op::LdrSHW, Op::LdrSBX, Op::LdrSHX, Op::LdrSW],
        [
            Op::LdurSBW,
            Op::LdurSHW,
            Op::LdurSBX,
            Op::LdurSHX,
            Op::LdurSW,
        ],
        [
            Op::LdrSBWReg,
            Op::LdrSHWReg,
            Op::LdrSBXReg,
            Op::LdrSHXReg,
            Op::LdrSWReg,
        ],
    ];
    let size = match bytes {
        1 => 0,
        2 => 1,
        _ => 4,
    };
    OPS[form as usize][if size == 4 {
        4
    } else {
        size + if to == 64 { 2 } else { 0 }
    }]
}

fn indexed_access(store: bool, bytes: u32) -> Op {
    match bytes {
        1 => {
            if store {
                Op::StrBReg
            } else {
                Op::LdrBReg
            }
        }
        2 => {
            if store {
                Op::StrHReg
            } else {
                Op::LdrHReg
            }
        }
        4 => {
            if store {
                Op::StrWReg
            } else {
                Op::LdrWReg
            }
        }
        _ => {
            if store {
                Op::StrXReg
            } else {
                Op::LdrXReg
            }
        }
    }
}

fn unscaled_access(store: bool, bytes: u32, fp: bool) -> Op {
    if fp {
        return if bytes == 4 {
            if store { Op::SturS } else { Op::LdurS }
        } else if store {
            Op::SturD
        } else {
            Op::LdurD
        };
    }
    match bytes {
        1 => {
            if store {
                Op::SturB
            } else {
                Op::LdurB
            }
        }
        2 => {
            if store {
                Op::SturH
            } else {
                Op::LdurH
            }
        }
        4 => {
            if store {
                Op::SturW
            } else {
                Op::LdurW
            }
        }
        _ => {
            if store {
                Op::SturX
            } else {
                Op::LdurX
            }
        }
    }
}

// The access takes the low twelve symbol bits from a scaled relocation.
fn page_access(out: &mut Function, symbol: SymbolId, displacement: i64, bytes: u32) {
    let access = out.code.last_mut().unwrap();
    access.fixup = match bytes {
        1 => Fixup::ByteOffset,
        2 => Fixup::HalfOffset,
        4 => Fixup::WordOffset,
        8 => Fixup::DoubleOffset,
        _ => Fixup::QuadOffset,
    };
    access.target = symbol;
    access.addend = displacement as i32;
}

struct IndexedOffset {
    offset: Value,
    r#type: Type,
    bits: u32,
    scale: u64,
    displacement: u64,
    literal: bool,
    sign: bool,
    index_extension: u32,
}

impl Selector<'_> {
    /// Whether another module may hold the symbol, so that its address comes
    /// from the global offset table. In position-independent code that is any
    /// symbol others can see. An object that may be put in a loaded library,
    /// or in a program that can move, has to expect it of the symbols that it
    /// only declares.
    pub(super) fn may_be_elsewhere(&self, symbol: SymbolId) -> bool {
        let target = &self.program_.symbols[symbol as usize];
        let declared = matches!(
            target.kind,
            SymbolKind::GlobalDeclaration | SymbolKind::FunctionDeclaration
        );
        (self.pic_ || (declared && (self.loaded_ || self.movable_)))
            && target.metadata.facts.binding != SBM_INTERNAL
            && !self.program_.has_local_elf_visibility(symbol)
    }

    // ADRP and the scaled :lo12: fixup require a local, aligned address.
    pub(super) fn page_offset(&self, pointer: Value, displacement: i64, bytes: u32) -> bool {
        if self.level_ == 0
            || self.named_.darwin
            || !pointer.is(ValueKind::Symbol)
            || !power_of_two(u64::from(bytes))
            || bytes > 16
            || !(0..(1 << 24)).contains(&displacement)
            || displacement % i64::from(bytes) != 0
        {
            return false;
        }
        let symbol = &self.program_.symbols[pointer.index as usize];
        let declared = symbol.kind == SymbolKind::GlobalDeclaration;
        if (!declared && symbol.kind != SymbolKind::GlobalDefinition)
            || symbol.metadata.facts.storage == GSM_THREAD_LOCAL
            || symbol.metadata.facts.binding == SBM_WEAK
            || self.may_be_elsewhere(pointer.index)
        {
            return false;
        }
        let global = &self.program_.globals[symbol.detail as usize];
        let mut align = 0;
        if global.typed {
            align = data_alignment(global.r#type);
        } else if !declared && global.item_count <= 64 {
            global_size(self.program_, global, &mut align);
        }
        align.min(16) >= bytes
    }

    // Consume a single-use global address and its optional literal index.
    pub(super) fn global_access(&mut self, addr: &Instruction) -> Result<InstId, Error> {
        if addr.next == kNoId || self.uses_[addr.result as usize] != 1 {
            return Ok(kNoId);
        }
        let mut at = addr.next;
        let mut pointer = Value::temp(addr.result);
        let mut displacement = 0;
        let body = self.body_;
        if body.instructions[at as usize].op == Opcode::Index {
            let index = &body.instructions[at as usize];
            if index.ops[0] != pointer
                || !index.ops[1].is(ValueKind::Integer)
                || self.uses_[index.result as usize] != 1
                || index.next == kNoId
            {
                return Ok(kNoId);
            }
            displacement = body.literals[index.ops[1].index as usize]
                .low
                .wrapping_mul(storage_bytes(index.r#type)) as i64;
            pointer = Value::temp(index.result);
            at = index.next;
        }
        let memory = &body.instructions[at as usize];
        let store = memory.op == Opcode::Store;
        if (!store && memory.op != Opcode::Load)
            || memory.ops[usize::from(store)] != pointer
            || (!self.word_accesses_.is_empty() && self.word_accesses_[at as usize] != 0)
        {
            return Ok(kNoId);
        }
        let vector = memory.r#type.kind() == TypeKind::V128;
        let bytes = storage_bytes(memory.r#type) as u32;
        let data = memory.ops[0];
        if (!vector && (memory_value(memory.r#type) || bytes > 8))
            || (store
                && !vector
                && !data.is(ValueKind::Temp)
                && !data.is(ValueKind::Integer)
                && !data.is(ValueKind::Float))
            || !self.page_offset(addr.ops[0], displacement, bytes)
        {
            return Ok(kNoId);
        }
        let base = self.registers_[addr.result as usize];
        let base = if base == kNoId { 10 } else { base };
        let fp = if vector || !memory.r#type.is_float() {
            kNoId
        } else if !store {
            self.vectors_[memory.result as usize]
        } else if data.is(ValueKind::Temp) {
            self.vectors_[data.index as usize]
        } else {
            kNoId
        };
        let convert = if !store && !vector && fp == kNoId {
            signed_extension(body, memory, self.uses_[memory.result as usize])
        } else {
            None
        };
        let result = convert.map_or(memory.result, |extension| extension.result);
        // Prepare the stored value before ADRP replaces the base.
        let reg = if vector {
            if store {
                self.vector_value(data, 16)?
            } else {
                let vector = self.vectors_[result as usize];
                if vector == kNoId { 16 } else { vector }
            }
        } else if fp != kNoId {
            fp
        } else if store {
            self.zero_or_register(data, memory.r#type, 11)?
        } else {
            let general = self.registers_[result as usize];
            if general == kNoId { 9 } else { general }
        };
        self.out_
            .reference(Op::Adrp, Fixup::Page, addr.ops[0].index, base, 0)?;
        self.out_.code.last_mut().unwrap().addend = displacement as i32;
        if vector {
            self.out_
                .emit(if store { Op::StrQ } else { Op::LdrQ }, reg, base, 0, 0)?;
        } else if let Some(convert) = convert {
            let op = signed_load(bytes, integer_bits(convert.r#type.kind()), Offset::Scaled);
            self.out_.emit(op, reg, base, 0, 0)?;
        } else if fp == kNoId {
            self.access(store, reg, base, 0, bytes)?;
        } else {
            let op = if bytes == 4 {
                if store { Op::StrS } else { Op::LdrS }
            } else if store {
                Op::StrD
            } else {
                Op::LdrD
            };
            self.out_.emit(op, reg, base, 0, 0)?;
        }
        page_access(self.out_, addr.ops[0].index, displacement, bytes);
        if !store && vector {
            self.save_vector(reg, result)?;
        } else if !store && fp == kNoId {
            self.save(reg, result, memory.r#type.kind() != TypeKind::I1)?;
        }
        Ok(if convert.is_some() { memory.next } else { at })
    }

    pub(super) fn vector_page_access(&mut self, inst: &Instruction) -> Result<bool, Error> {
        let store = inst.op == Opcode::Store;
        let pointer = inst.ops[usize::from(store)];
        if !self.page_offset(pointer, 0, 16) {
            return Ok(false);
        }
        let reg = if store {
            self.vector_value(inst.ops[0], 16)?
        } else {
            let vector = self.vectors_[inst.result as usize];
            if vector == kNoId { 16 } else { vector }
        };
        self.out_
            .reference(Op::Adrp, Fixup::Page, pointer.index, 10, 0)?;
        self.out_
            .emit(if store { Op::StrQ } else { Op::LdrQ }, reg, 10, 0, 0)?;
        page_access(self.out_, pointer.index, 0, 16);
        if !store {
            self.save_vector(reg, inst.result)?;
        }
        Ok(true)
    }

    // Scalar stores and selects can read register 31 as zero.
    pub(super) fn zero_or_register(
        &mut self,
        source: Value,
        r#type: Type,
        scratch: u32,
    ) -> Result<u32, Error> {
        if source.is(ValueKind::Integer)
            && (r#type.is_integer() || r#type.is_pointer())
            && self.body_.literals[source.index as usize].low == 0
        {
            return Ok(31);
        }
        if source.is(ValueKind::Float)
            && (r#type.kind() == TypeKind::F32 || r#type.kind() == TypeKind::F64)
            && self.body_.literals[source.index as usize].low == 0
            && self.body_.literals[source.index as usize].high == 0
        {
            return Ok(31);
        }
        self.operand_register(source, r#type, scratch)
    }

    pub(super) fn signed_access(&mut self, load: &Instruction) -> Result<InstId, Error> {
        if load.op != Opcode::Load
            || !load.r#type.is_integer()
            || self.vectors_[load.result as usize] != kNoId
        {
            return Ok(kNoId);
        }
        let Some(extension) = signed_extension(self.body_, load, self.uses_[load.result as usize])
        else {
            return Ok(kNoId);
        };
        self.scalar_access(load, Some(extension))?;
        Ok(load.next)
    }

    pub(super) fn scalar_access(
        &mut self,
        inst: &Instruction,
        extension: Option<&Instruction>,
    ) -> Result<(), Error> {
        let store = inst.op == Opcode::Store;
        let pointer = inst.ops[usize::from(store)];
        let value = inst.ops[0];
        let bytes = storage_bytes(inst.r#type) as u32;
        let mut offset = 0;
        let base;
        let page = self.page_offset(pointer, 0, bytes);
        if page {
            base = 10;
            self.out_
                .reference(Op::Adrp, Fixup::Page, pointer.index, base, 0)?;
        } else if pointer.is(ValueKind::Slot)
            && data_alignment(self.body_.slots[pointer.index as usize].r#type) <= 16
            && (self.slots_[pointer.index as usize]).rem_euclid(bytes) == 0
            && self.slots_[pointer.index as usize] / bytes < 4096
        {
            base = self.frame_base();
            offset = self.slots_[pointer.index as usize];
        } else {
            base = self.address_register(pointer, 10)?;
        }
        let fp = if !store {
            self.vectors_[inst.result as usize]
        } else if value.is(ValueKind::Temp) {
            self.vectors_[value.index as usize]
        } else {
            kNoId
        };
        if fp != kNoId {
            let op = if bytes == 4 {
                if store { Op::StrS } else { Op::LdrS }
            } else if store {
                Op::StrD
            } else {
                Op::LdrD
            };
            self.out_.emit(op, fp, base, 0, (offset / bytes) << 10)?;
            if page {
                page_access(self.out_, pointer.index, 0, bytes);
            }
        } else {
            let result = extension.map_or(inst.result, |extension| extension.result);
            let reg = if store {
                self.zero_or_register(value, inst.r#type, 11)?
            } else {
                let general = self.registers_[result as usize];
                if general == kNoId { 9 } else { general }
            };
            if let Some(extension) = extension {
                let op = signed_load(bytes, integer_bits(extension.r#type.kind()), Offset::Scaled);
                self.out_.emit(op, reg, base, 0, (offset / bytes) << 10)?;
            } else {
                self.access(store, reg, base, offset, bytes)?;
            }
            if page {
                page_access(self.out_, pointer.index, 0, bytes);
            }
            if !store {
                self.save(reg, result, inst.r#type.kind() != TypeKind::I1)?;
            }
        }
        Ok(())
    }

    // A store must have both data registers before writing either word.
    pub(super) fn emit_scalar_pair(
        &mut self,
        low: &Instruction,
        high: &Instruction,
        base: Value,
        offset: u64,
    ) -> Result<bool, BadAlloc> {
        let store = low.op == Opcode::Store;
        let bytes = storage_bytes(low.r#type);
        let floating = low.r#type.is_float();
        if high.op != low.op
            || high.r#type != low.r#type
            || (low.flags | high.flags) & IF_VOLATILE.0 != 0
            || !(low.r#type.is_integer() || low.r#type.is_pointer() || floating)
            || (bytes != 4 && bytes != 8)
            || !offset.is_multiple_of(bytes)
            || offset / bytes > 63
            || !base.is(ValueKind::Temp)
            || self.registers_[base.index as usize] == kNoId
        {
            return Ok(false);
        }
        let reg = |inst: &Instruction| {
            let value = if store {
                inst.ops[0]
            } else {
                Value::temp(inst.result)
            };
            if value.is(ValueKind::Temp) {
                return if floating {
                    self.vectors_[value.index as usize]
                } else {
                    self.registers_[value.index as usize]
                };
            }
            if !floating
                && value.is(ValueKind::Integer)
                && self.body_.literals[value.index as usize].low == 0
            {
                31
            } else {
                kNoId
            }
        };
        let lo = reg(low);
        let hi = reg(high);
        if lo == kNoId || hi == kNoId || (!store && lo == hi) {
            return Ok(false);
        }
        let op = if floating {
            if bytes == 4 {
                if store { Op::StpS } else { Op::LdpS }
            } else if store {
                Op::StpD
            } else {
                Op::LdpD
            }
        } else if bytes == 4 {
            if store { Op::StpW } else { Op::LdpW }
        } else if store {
            Op::StpX
        } else {
            Op::LdpX
        };
        self.out_.emit(
            op,
            lo,
            self.registers_[base.index as usize],
            0,
            ((offset / bytes) as u32) << 15 | (hi << 10),
        )?;
        Ok(true)
    }

    pub(super) fn paired_access(&mut self, low: &Instruction) -> Result<InstId, BadAlloc> {
        let store = low.op == Opcode::Store;
        let base = low.ops[usize::from(store)];
        if low.next == kNoId || !base.is(ValueKind::Temp) {
            return Ok(kNoId);
        }
        let body = self.body_;
        let index = &body.instructions[low.next as usize];
        if index.op != Opcode::Index
            || index.next == kNoId
            || index.ops[0] != base
            || !following_field(body, index, storage_bytes(low.r#type))
            || self.uses_[index.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let high = &body.instructions[index.next as usize];
        if high.ops[usize::from(store)] != Value::temp(index.result)
            || !self.emit_scalar_pair(low, high, base, 0)?
        {
            return Ok(kNoId);
        }
        Ok(index.next)
    }

    pub(super) fn paired_fields(&mut self, first: &Instruction) -> Result<InstId, BadAlloc> {
        if !first.ops[0].is(ValueKind::Temp)
            || self.registers_[first.ops[0].index as usize] == kNoId
            || !first.ops[1].is(ValueKind::Integer)
            || first.next == kNoId
            || self.uses_[first.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let next = &body.instructions[first.next as usize];
        if next.next == kNoId {
            return Ok(kNoId);
        }
        let together = next.op == Opcode::Index;
        let second = if together {
            next
        } else {
            &body.instructions[next.next as usize]
        };
        if second.op != Opcode::Index
            || second.next == kNoId
            || second.ops[0] != first.ops[0]
            || !second.ops[1].is(ValueKind::Integer)
            || self.uses_[second.result as usize] != 1
        {
            return Ok(kNoId);
        }
        // When both addresses precede both accesses, associate each register
        // with its offset through the actual address operands.
        let a = if together {
            &body.instructions[second.next as usize]
        } else {
            next
        };
        let store = a.op == Opcode::Store;
        let last = if together { a.next } else { second.next };
        if (!store && a.op != Opcode::Load) || last == kNoId {
            return Ok(kNoId);
        }
        let b = &body.instructions[last as usize];
        let bytes = storage_bytes(a.r#type) as u32;
        if b.op != a.op {
            return Ok(kNoId);
        }
        let a_ptr = a.ops[usize::from(store)];
        let b_ptr = b.ops[usize::from(store)];
        let reversed = together && a_ptr == Value::temp(second.result);
        if a_ptr
            != Value::temp(if reversed {
                second.result
            } else {
                first.result
            })
            || b_ptr
                != Value::temp(if reversed {
                    first.result
                } else {
                    second.result
                })
        {
            return Ok(kNoId);
        }
        let left = body.literals[first.ops[1].index as usize]
            .low
            .wrapping_mul(storage_bytes(first.r#type));
        let right = body.literals[second.ops[1].index as usize]
            .low
            .wrapping_mul(storage_bytes(second.r#type));
        let offset = left.min(right);
        let first_low = (left < right) != reversed;
        if left.max(right) - offset != u64::from(bytes)
            || !self.emit_scalar_pair(
                if first_low { a } else { b },
                if first_low { b } else { a },
                first.ops[0],
                offset,
            )?
        {
            return Ok(kNoId);
        }
        Ok(last)
    }

    pub(super) fn paired_store(&mut self, index: &Instruction) -> Result<InstId, BadAlloc> {
        if !index.ops[0].is(ValueKind::Temp)
            || self.uses_[index.result as usize] != 1
            || index.next == kNoId
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let low = &body.instructions[index.next as usize];
        if low.op != Opcode::Store || low.next == kNoId || low.ops[1] != index.ops[0] {
            return Ok(kNoId);
        }
        let high = &body.instructions[low.next as usize];
        if !following_field(body, index, storage_bytes(low.r#type))
            || high.ops[1] != Value::temp(index.result)
            || !self.emit_scalar_pair(low, high, index.ops[0], 0)?
        {
            return Ok(kNoId);
        }
        Ok(low.next)
    }

    pub(super) fn extended_subscript(
        &self,
        convert: &Instruction,
        offset: &mut Value,
        scale: &mut u64,
        at: &mut InstId,
    ) -> i32 {
        let from = convert_source_type(convert);
        if (convert.sub != ConvertOp::SExt.0 && convert.sub != ConvertOp::ZExt.0)
            || convert.next == kNoId
            || self.uses_[convert.result as usize] != 1
            || !from.is_integer()
            || integer_bits(from.kind()) > 32
            || from.kind() == TypeKind::I1
            || !convert.ops[0].is(ValueKind::Temp)
            || self.rematerialized(convert.result)
        {
            return -1;
        }
        let body = self.body_;
        let mut wide = Value::temp(convert.result);
        let mut id = convert.next;
        let mut user = &body.instructions[id as usize];
        let mut factor = 0;
        if user.op == Opcode::Binary
            && user.sub == BinaryOp::Mul.0
            && user.r#type.kind() == TypeKind::I64
            && self.uses_[user.result as usize] == 1
            && user.next != kNoId
        {
            let k = usize::from(user.ops[0] == wide);
            if user.ops[1 - k] != wide || !user.ops[k].is(ValueKind::Integer) {
                return -1;
            }
            factor = body.literals[user.ops[k].index as usize].low;
            wide = Value::temp(user.result);
            id = user.next;
            user = &body.instructions[id as usize];
            if !power_of_two(factor) || storage_bytes(user.r#type) != 1 {
                return -1;
            }
        }
        if user.op != Opcode::Index || user.ops[1] != wide || user.ops[0] == wide {
            return -1;
        }
        *offset = convert.ops[0];
        *scale = if factor != 0 {
            factor
        } else {
            storage_bytes(user.r#type)
        };
        *at = id;
        i32::from(convert.sub == ConvertOp::SExt.0)
    }

    // Consume adjacent single-use address producers, leaving memory order intact.
    pub(super) fn address_sequence(&mut self, id: InstId) -> Result<InstId, Error> {
        let body = self.body_;
        let first = &body.instructions[id as usize];
        if first.op == Opcode::Addr {
            return self.global_access(first);
        }
        if first.op == Opcode::Index {
            let mut last = self.paired_fields(first)?;
            if last == kNoId {
                last = self.paired_store(first)?;
            }
            if last != kNoId {
                return Ok(last);
            }
        }
        let mut index_id = id;
        let mut offset = first.ops[1];
        let mut scale = storage_bytes(first.r#type);
        let mut extended = -1;
        if first.op == Opcode::Convert {
            extended = self.extended_subscript(first, &mut offset, &mut scale, &mut index_id);
            if extended < 0 {
                return Ok(kNoId);
            }
        }
        if first.op == Opcode::Binary {
            if first.next == kNoId
                || first.sub != BinaryOp::Mul.0
                || first.r#type.kind() != TypeKind::I64
                || self.uses_[first.result as usize] != 1
            {
                return Ok(kNoId);
            }
            let index = &body.instructions[first.next as usize];
            if index.op != Opcode::Index
                || storage_bytes(index.r#type) != 1
                || index.ops[1] != Value::temp(first.result)
            {
                return Ok(kNoId);
            }
            let mut factor = first.ops[0];
            if !factor.is(ValueKind::Integer) {
                std::mem::swap(&mut factor, &mut offset);
            }
            if !offset.is(ValueKind::Temp) {
                return Ok(kNoId);
            }
            scale = if factor.is(ValueKind::Integer) {
                body.literals[factor.index as usize].low
            } else {
                0
            };
            if !power_of_two(scale)
                && (factor.is(ValueKind::Temp) || factor.is(ValueKind::Integer))
                && index.ops[0].is(ValueKind::Temp)
                && self.registers_[index.ops[0].index as usize] != kNoId
            {
                let base = self.registers_[index.ops[0].index as usize];
                let element = self.operand_register(offset, first.r#type, 10)?;
                let stride = self.operand_register(factor, first.r#type, 11)?;
                let dest = self.registers_[index.result as usize];
                let dest = if dest == kNoId { 9 } else { dest };
                self.out_
                    .emit(Op::Madd, dest, element, stride, base << 10)?;
                self.save(dest, index.result, true)?;
                return Ok(first.next);
            }
            index_id = first.next;
        }
        if !offset.is(ValueKind::Integer) && !(offset.is(ValueKind::Temp) && power_of_two(scale)) {
            return Ok(kNoId);
        }
        let index = &body.instructions[index_id as usize];
        let r#type = self.type_of(offset, Type::scalar(TypeKind::I64));
        let bits = integer_bits(r#type.kind());
        if bits == 0 || bits > 64 {
            return Ok(kNoId);
        }
        let literal = offset.is(ValueKind::Integer);
        let displacement = if literal {
            body.literals[offset.index as usize].low.wrapping_mul(scale)
        } else {
            0
        };
        let sign = if extended >= 0 {
            extended == 1
        } else {
            !is_unsigned(r#type.kind()) && r#type.kind() != TypeKind::I1
        };
        let part = match bits {
            64 => 3,
            32 => 2,
            16 => 1,
            _ => 0,
        };
        let extension = part | if bits < 64 && sign { 4 } else { 0 };
        let index_extension = if bits == 64 {
            3
        } else if sign {
            6
        } else {
            2
        };
        // Skip up to three coalesced copies whose source registers remain live.
        let mut next = index.next;
        for _ in 0..3 {
            if next == kNoId || self.aliases_.is_empty() {
                break;
            }
            let candidate = &body.instructions[next as usize];
            if candidate.result == kNoId
                || candidate.next == kNoId
                || self.aliases_[candidate.result as usize] == candidate.result
            {
                break;
            }
            next = candidate.next;
        }
        if next != kNoId
            && self.uses_[index.result as usize] == 1
            && let Some(last) = self.indexed_memory_access(
                index,
                next,
                IndexedOffset {
                    offset,
                    r#type,
                    bits,
                    scale,
                    displacement,
                    literal,
                    sign,
                    index_extension,
                },
            )?
        {
            return Ok(last);
        }
        let magnitude = if (displacement as i64) < 0 {
            0u64.wrapping_sub(displacement)
        } else {
            displacement
        };
        let imm_shift = if magnitude & 4095 == 0 { 12 } else { 0 };
        if (literal && (magnitude >> imm_shift) > 4095)
            || (!literal && bits < 64 && sign && scale > 16)
        {
            return Ok(kNoId);
        }
        let base = self.address_register(index.ops[0], 10)?;
        let dest = self.registers_[index.result as usize];
        let dest = if dest == kNoId { 9 } else { dest };
        if literal {
            self.out_.emit(
                if (displacement as i64) < 0 {
                    Op::SubI
                } else {
                    Op::AddI
                },
                dest,
                base,
                0,
                (if imm_shift != 0 { 1 << 22 } else { 0 })
                    | ((magnitude >> imm_shift) as u32) << 10,
            )?;
        } else {
            let mut shift = 0;
            while 1u64 << shift != scale {
                shift += 1;
            }
            let subscript = self.operand_register(offset, r#type, 11)?;
            self.out_.emit(
                Op::Add,
                dest,
                base,
                subscript,
                (shift << 10)
                    | if bits < 64 && scale <= 16 {
                        (1 << 21) | (extension << 13)
                    } else {
                        0
                    },
            )?;
        }
        self.save(dest, index.result, true)?;
        Ok(index_id)
    }

    fn indexed_memory_access(
        &mut self,
        index: &Instruction,
        next: InstId,
        IndexedOffset {
            offset,
            r#type,
            bits,
            scale,
            displacement,
            literal,
            sign,
            index_extension,
        }: IndexedOffset,
    ) -> Result<Option<InstId>, Error> {
        let body = self.body_;
        let memory = &body.instructions[next as usize];
        let store = memory.op == Opcode::Store;
        let pointer = memory.ops[usize::from(store)];
        let consumes = (store || memory.op == Opcode::Load)
            && pointer.is(ValueKind::Temp)
            && (if self.aliases_.is_empty() {
                pointer.index
            } else {
                self.aliases_[pointer.index as usize]
            }) == index.result;
        let vector_offset = if literal {
            (displacement % 16 == 0 && displacement / 16 < 4096)
                || displacement.wrapping_add(256) < 512
        } else {
            bits >= 32 && (scale == 1 || scale == 16)
        };
        if consumes
            && memory.r#type.kind() == TypeKind::V128
            && vector_offset
            && index.ops[0].is(ValueKind::Temp)
        {
            let base = self.address_register(index.ops[0], 10)?;
            let reg = if store {
                self.vector_value(memory.ops[0], 16)?
            } else {
                let vector = self.vectors_[memory.result as usize];
                if vector == kNoId { 16 } else { vector }
            };
            if !literal {
                let subscript = self.operand_register(offset, r#type, 11)?;
                self.out_.emit(
                    if store { Op::StrQReg } else { Op::LdrQReg },
                    reg,
                    base,
                    subscript,
                    (index_extension << 13) | (u32::from(scale != 1) << 12),
                )?;
            } else if displacement % 16 == 0 && displacement / 16 < 4096 {
                self.out_.emit(
                    if store { Op::StrQ } else { Op::LdrQ },
                    reg,
                    base,
                    0,
                    ((displacement / 16) as u32) << 10,
                )?;
            } else {
                self.out_.emit(
                    if store { Op::SturQ } else { Op::LdurQ },
                    reg,
                    base,
                    0,
                    (displacement as u32 & 511) << 12,
                )?;
            }
            if !store {
                self.save_vector(reg, memory.result)?;
            }
            return Ok(Some(next));
        }
        if consumes && !memory_value(memory.r#type) {
            let bytes = storage_bytes(memory.r#type) as u32;
            let fits = power_of_two(u64::from(bytes))
                && bytes <= 8
                && if literal {
                    (displacement % u64::from(bytes) == 0 && displacement / u64::from(bytes) < 4096)
                        || displacement.wrapping_add(256) < 512
                } else {
                    scale == 1 || scale == u64::from(bytes)
                };
            let data = memory.ops[0];
            if fits
                && (!store
                    || data.is(ValueKind::Temp)
                    || data.is(ValueKind::Integer)
                    || data.is(ValueKind::Float))
            {
                let base = self.address_register(index.ops[0], 10)?;
                let fp = if !memory.r#type.is_float() {
                    kNoId
                } else if !store {
                    self.vectors_[memory.result as usize]
                } else if data.is(ValueKind::Temp) {
                    self.vectors_[data.index as usize]
                } else {
                    kNoId
                };
                let convert = if !store && fp == kNoId {
                    signed_extension(body, memory, self.uses_[memory.result as usize])
                } else {
                    None
                };
                let result = convert.map_or(memory.result, |extension| extension.result);
                let reg = if fp != kNoId {
                    fp
                } else if store {
                    self.zero_or_register(data, memory.r#type, 9)?
                } else {
                    let general = self.registers_[result as usize];
                    if general == kNoId { 9 } else { general }
                };
                if literal {
                    if displacement % u64::from(bytes) != 0
                        || displacement / u64::from(bytes) >= 4096
                    {
                        let op = if let Some(convert) = convert {
                            signed_load(
                                bytes,
                                integer_bits(convert.r#type.kind()),
                                Offset::Unscaled,
                            )
                        } else {
                            unscaled_access(store, bytes, fp != kNoId)
                        };
                        self.out_
                            .emit(op, reg, base, 0, (displacement as u32 & 511) << 12)?;
                    } else if let Some(convert) = convert {
                        let op =
                            signed_load(bytes, integer_bits(convert.r#type.kind()), Offset::Scaled);
                        self.out_.emit(
                            op,
                            reg,
                            base,
                            0,
                            ((displacement / u64::from(bytes)) as u32) << 10,
                        )?;
                    } else if fp == kNoId {
                        self.access(store, reg, base, displacement as u32, bytes)?;
                    } else {
                        let op = if bytes == 4 {
                            if store { Op::StrS } else { Op::LdrS }
                        } else if store {
                            Op::StrD
                        } else {
                            Op::LdrD
                        };
                        self.out_.emit(
                            op,
                            reg,
                            base,
                            0,
                            ((displacement / u64::from(bytes)) as u32) << 10,
                        )?;
                    }
                } else {
                    let mut subscript = self.operand_register(offset, r#type, 11)?;
                    if bits < 32 && sign {
                        self.out_
                            .emit(Op::Sbfm, 11, subscript, 0, (bits - 1) << 10)?;
                        subscript = 11;
                    }
                    let op = if let Some(convert) = convert {
                        signed_load(bytes, integer_bits(convert.r#type.kind()), Offset::Register)
                    } else if fp == kNoId {
                        indexed_access(store, bytes)
                    } else if bytes == 4 {
                        if store { Op::StrSReg } else { Op::LdrSReg }
                    } else if store {
                        Op::StrDReg
                    } else {
                        Op::LdrDReg
                    };
                    self.out_.emit(
                        op,
                        reg,
                        base,
                        subscript,
                        (index_extension << 13) | (u32::from(scale != 1) << 12),
                    )?;
                }
                if !store && fp == kNoId {
                    self.save(reg, result, memory.r#type.kind() != TypeKind::I1)?;
                }
                return Ok(Some(if convert.is_some() { memory.next } else { next }));
            }
        }

        Ok(None)
    }
}
