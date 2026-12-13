//! Translation of dev/src/aarch64/vector_forms.cpp.
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, Value, kNoId};
use super::lowir_types_h::{Opcode, TypeKind, ValueKind, VectorOp};

fn vector_op(inst: &Instruction, op: VectorOp) -> bool {
    inst.op == Opcode::Vector && inst.sub == op.0
}

impl Selector<'_> {
    // LDR D clears the upper half as the move from a general register does.
    pub(super) fn vector_load(&mut self, load: &Instruction) -> Result<InstId, Error> {
        if load.op != Opcode::Load
            || load.r#type.kind() != TypeKind::I64
            || load.next == kNoId
            || self.uses_[load.result as usize] != 1
            || self.vectors_[load.result as usize] != kNoId
        {
            return Ok(kNoId);
        }
        let made = &self.body_.instructions[load.next as usize];
        if !vector_op(made, VectorOp::Fromi64) || made.ops[0] != Value::temp(load.result) {
            return Ok(kNoId);
        }
        let base = self.address_register(load.ops[0], 10)?;
        let dest = self.vectors_[made.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        self.out_.emit(Op::LdrD, dest, base, 0, 0)?;
        self.save_vector(dest, made.result)?;
        Ok(load.next)
    }

    // The low eight bytes of a vector stored by the next instruction are STR D.
    pub(super) fn vector_store(&mut self, extract: &Instruction) -> Result<InstId, Error> {
        if extract.next == kNoId || self.uses_[extract.result as usize] != 1 {
            return Ok(kNoId);
        }
        let at = extract.next;
        let store = &self.body_.instructions[at as usize];
        let low = Value::temp(extract.result);
        if store.op != Opcode::Store
            || store.r#type.kind() != TypeKind::I64
            || store.ops[0] != low
            || store.ops[1] == low
            || (!self.word_accesses_.is_empty() && self.word_accesses_[at as usize] != 0)
        {
            return Ok(kNoId);
        }
        let source = self.vector_value(extract.ops[0], 16)?;
        let base = self.address_register(store.ops[1], 10)?;
        self.out_.emit(Op::StrD, source, base, 0, 0)?;
        Ok(at)
    }

    // Interleaved low lanes extend with UXTL or SXTL. A following addition
    // of wide lanes folds into UADDW or SADDW.
    pub(super) fn vector_extension(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let bytes = vector_op(first, VectorOp::Punpcklbw);
        if (!bytes && !vector_op(first, VectorOp::Punpcklwd))
            || first.next == kNoId
            || self.uses_[first.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let zero = |value: Value| {
            if !value.is(ValueKind::Temp) || body.temps[value.index as usize].def == kNoId {
                return false;
            }
            vector_op(
                &body.instructions[body.temps[value.index as usize].def as usize],
                VectorOp::Pzero,
            )
        };
        let mut wide = first;
        let mut sign = false;
        if !zero(first.ops[1]) {
            let shift = &body.instructions[first.next as usize];
            sign = vector_op(
                shift,
                if bytes {
                    VectorOp::Psrawi
                } else {
                    VectorOp::Psradi
                },
            );
            if first.ops[0] != first.ops[1]
                || (!sign
                    && !vector_op(
                        shift,
                        if bytes {
                            VectorOp::Psrlwi
                        } else {
                            VectorOp::Psrldi
                        },
                    ))
                || shift.ops[0] != Value::temp(first.result)
                || !shift.ops[2].is(ValueKind::Integer)
                || body.literals[shift.ops[2].index as usize].low != if bytes { 8 } else { 16 }
            {
                return Ok(kNoId);
            }
            wide = shift;
        }
        let source = self.vector_value(first.ops[0], 16)?;
        if wide.next != kNoId && self.uses_[wide.result as usize] == 1 {
            let sum = &body.instructions[wide.next as usize];
            let lanes = Value::temp(wide.result);
            if vector_op(
                sum,
                if bytes {
                    VectorOp::Paddw
                } else {
                    VectorOp::Paddd
                },
            ) && (sum.ops[0] == lanes) != (sum.ops[1] == lanes)
            {
                let other = self.vector_value(sum.ops[usize::from(sum.ops[0] == lanes)], 17)?;
                let dest = self.vectors_[sum.result as usize];
                let dest = if dest == kNoId { 16 } else { dest };
                self.out_.emit(
                    if sign { Op::VSaddw } else { Op::VUaddw },
                    dest,
                    other,
                    source,
                    u32::from(!bytes) << 22,
                )?;
                self.save_vector(dest, sum.result)?;
                return Ok(wide.next);
            }
        }
        let dest = self.vectors_[wide.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        self.out_.emit(
            if sign { Op::VSshll } else { Op::VUshll },
            dest,
            source,
            0,
            (if bytes { 1 } else { 2 }) << 19,
        )?;
        self.save_vector(dest, wide.result)?;
        Ok(if std::ptr::eq(wide, first) {
            body.temps[first.result as usize].def
        } else {
            first.next
        })
    }

    // SSRA and USRA require the accumulator and sum in the same register.
    pub(super) fn shift_accumulate(&mut self, shift: &Instruction) -> Result<InstId, Error> {
        let op = VectorOp(shift.sub);
        let arithmetic = op.0 >= VectorOp::Psrawi.0;
        let lane = u32::from(op.0)
            - u32::from(
                if arithmetic {
                    VectorOp::Psrawi
                } else {
                    VectorOp::Psrlwi
                }
                .0,
            );
        let width = 16u32 << lane;
        if shift.next == kNoId
            || self.uses_[shift.result as usize] != 1
            || !shift.ops[2].is(ValueKind::Integer)
        {
            return Ok(kNoId);
        }
        let count = self.body_.literals[shift.ops[2].index as usize].low;
        let sum = &self.body_.instructions[shift.next as usize];
        let shifted = Value::temp(shift.result);
        let add = match lane {
            0 => VectorOp::Paddw,
            1 => VectorOp::Paddd,
            _ => VectorOp::Paddq,
        };
        if count == 0
            || count >= u64::from(width)
            || !vector_op(sum, add)
            || (sum.ops[0] == shifted) == (sum.ops[1] == shifted)
        {
            return Ok(kNoId);
        }
        let acc = sum.ops[usize::from(sum.ops[0] == shifted)];
        let dest = self.vectors_[sum.result as usize];
        if !acc.is(ValueKind::Temp) || dest == kNoId || self.vectors_[acc.index as usize] != dest {
            return Ok(kNoId);
        }
        let source = self.vector_value(shift.ops[0], 16)?;
        self.out_.emit(
            if arithmetic { Op::VSsra } else { Op::VUsra },
            dest,
            source,
            0,
            ((2 * u64::from(width) - count) as u32) << 16,
        )?;
        Ok(shift.next)
    }

    pub(super) fn half_range(&self, value: Value, width: u32) -> bool {
        let body = self.body_;
        if !value.is(ValueKind::Temp) || body.temps[value.index as usize].def == kNoId {
            return false;
        }
        let def = &body.instructions[body.temps[value.index as usize].def as usize];
        if vector_op(
            def,
            if width == 16 {
                VectorOp::Psrawi
            } else {
                VectorOp::Psradi
            },
        ) {
            return def.ops[2].is(ValueKind::Integer)
                && body.literals[def.ops[2].index as usize].low >= 1;
        }
        if width != 32
            || !vector_op(def, VectorOp::Pshufd)
            || !def.ops[2].is(ValueKind::Integer)
            || body.literals[def.ops[2].index as usize].low != 0
            || !def.ops[0].is(ValueKind::Temp)
            || body.temps[def.ops[0].index as usize].def == kNoId
        {
            return false;
        }
        let made = &body.instructions[body.temps[def.ops[0].index as usize].def as usize];
        if !vector_op(made, VectorOp::Fromi32) || !made.ops[0].is(ValueKind::Integer) {
            return false;
        }
        let value = body.literals[made.ops[0].index as usize].low as i32;
        (-(1 << 30)..(1 << 30)).contains(&value)
    }

    // SHADD keeps the carry a wrapping sum drops. Both inputs must fit.
    pub(super) fn halving_add(&mut self, sum: &Instruction) -> Result<InstId, Error> {
        let words = vector_op(sum, VectorOp::Paddw);
        let width = if words { 16 } else { 32 };
        if sum.next == kNoId
            || self.uses_[sum.result as usize] != 1
            || !self.half_range(sum.ops[0], width)
            || !self.half_range(sum.ops[1], width)
        {
            return Ok(kNoId);
        }
        let shift = &self.body_.instructions[sum.next as usize];
        if !vector_op(
            shift,
            if words {
                VectorOp::Psrawi
            } else {
                VectorOp::Psradi
            },
        ) || shift.ops[0] != Value::temp(sum.result)
            || !shift.ops[2].is(ValueKind::Integer)
            || self.body_.literals[shift.ops[2].index as usize].low != 1
        {
            return Ok(kNoId);
        }
        let left = self.vector_value(sum.ops[0], 16)?;
        let right = self.vector_value(sum.ops[1], 17)?;
        let dest = self.vectors_[shift.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        self.out_.emit(
            Op::VShadd,
            dest,
            left,
            right,
            (if words { 1 } else { 2 }) << 22,
        )?;
        self.save_vector(dest, shift.result)?;
        Ok(sum.next)
    }
}
