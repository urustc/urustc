//! Translation of dev/src/wasm/select_switch.cpp.
use super::{
    lowir_instruction_h::{BlockId, Instruction, Value, convert_source_type, kNoId},
    lowir_types_h::{ConvertOp, Opcode, Type, TypeKind, ValueKind, integer_bits, is_unsigned},
    switch_plan_cpp::{cluster_switch_cases, dense_switch},
    switch_plan_h::CaseCluster,
    wasm_mir_h::{Error, Op, ValueType, block_type, value_type},
    wasm_selector_h::Selector,
};
use crate::compat::vector;

struct SwitchOps {
    constant: Op,
    subtract: Op,
    equal: Op,
    below: Op,
    within: Op,
    outside: Op,
}

fn switch_ops(ty: Type) -> Result<SwitchOps, Error> {
    if value_type(ty)? != ValueType::I32 {
        return Ok(SwitchOps {
            constant: Op::I64Const,
            subtract: Op::I64Sub,
            equal: Op::I64Eq,
            below: Op::I64LtS,
            within: Op::I64LeU,
            outside: Op::I64GtU,
        });
    }
    Ok(SwitchOps {
        constant: Op::I32Const,
        subtract: Op::I32Sub,
        equal: Op::I32Eq,
        below: if is_unsigned(ty.kind()) {
            Op::I32LtU
        } else {
            Op::I32LtS
        },
        within: Op::I32LeU,
        outside: Op::I32GtU,
    })
}

fn switch_literal(ty: Type, bits: u64) -> Result<u64, Error> {
    Ok(if value_type(ty)? == ValueType::I32 {
        bits as i32 as i64 as u64
    } else {
        bits
    })
}

fn case_value(ty: Type, mut bits: u64) -> i64 {
    let width = integer_bits(ty.kind());
    if width < 64 {
        let mask = (1u64 << width) - 1;
        bits &= mask;
        if !is_unsigned(ty.kind()) && bits & (1u64 << (width - 1)) != 0 {
            bits |= !mask;
        }
    }
    bits as i64
}

impl Selector<'_> {
    fn narrow_selector(&self, inst: &Instruction, operand: &mut Value, ty: &mut Type) -> bool {
        if !operand.is(ValueKind::Temp)
            || ty.kind() != TypeKind::I64
            || self.body_.temps[operand.index as usize].def == kNoId
        {
            return false;
        }
        let def = &self.body_.instructions[self.body_.temps[operand.index as usize].def as usize];
        let operation = ConvertOp(def.sub);
        if def.op != Opcode::Convert || !matches!(operation, ConvertOp::SExt | ConvertOp::ZExt) {
            return false;
        }
        let bits = integer_bits(convert_source_type(def).kind());
        if !matches!(bits, 8 | 16 | 32) {
            return false;
        }
        let sign = operation == ConvertOp::SExt;
        let narrow = Type::scalar(match bits {
            8 => {
                if sign {
                    TypeKind::I8
                } else {
                    TypeKind::U8
                }
            }
            16 => {
                if sign {
                    TypeKind::I16
                } else {
                    TypeKind::U16
                }
            }
            _ => {
                if sign {
                    TypeKind::I32
                } else {
                    TypeKind::U32
                }
            }
        });
        for i in (0..inst.extra_count).step_by(2) {
            let literal = self.body_.operands[(inst.extra_first + i) as usize];
            if !literal.is(ValueKind::Integer)
                || case_value(narrow, self.body_.literals[literal.index as usize].low)
                    != self.body_.literals[literal.index as usize].low as i64
            {
                return false;
            }
        }
        *operand = def.ops[0];
        *ty = narrow;
        true
    }

    pub(super) fn select_switch(&mut self, inst: &Instruction) -> Result<bool, Error> {
        let mut operand = inst.ops[0];
        let mut ty = self.operand_type(operand, Type::scalar(TypeKind::I64));
        if !ty.is_integer() || matches!(ty.kind(), TypeKind::I1 | TypeKind::I128) {
            return Ok(false);
        }
        self.narrow_selector(inst, &mut operand, &mut ty);
        let mut cases = Vec::new();
        for i in (0..inst.extra_count).step_by(2) {
            let at = (inst.extra_first + i) as usize;
            let literal = self.body_.operands[at];
            if !literal.is(ValueKind::Integer) {
                return Ok(false);
            }
            vector::push(
                &mut cases,
                (
                    case_value(ty, self.body_.literals[literal.index as usize].low),
                    self.body_.operands[at + 1].index,
                ),
            )?;
        }
        let mut clusters = Vec::new();
        let mut targets = Vec::new();
        let count = cases.len() as u32;
        cluster_switch_cases(&mut cases, &mut clusters, &mut targets, count)?;
        let selector = self.add_local(value_type(ty)?)?;
        self.viewed(operand, ty, !is_unsigned(ty.kind()))?;
        self.out_.emit(Op::LocalSet, &[selector.into()])?;
        if dense_switch(&cases, 4096, 4, 4) {
            self.switch_table(&cases, &targets, selector, ty, inst.ops[1].index)?;
        } else {
            self.switch_tree(
                &clusters,
                0,
                clusters.len(),
                selector,
                ty,
                inst.ops[1].index,
            )?;
        }
        Ok(true)
    }

    fn switch_tree(
        &mut self,
        clusters: &[CaseCluster],
        first: usize,
        past: usize,
        selector: u32,
        ty: Type,
        fallback: BlockId,
    ) -> Result<(), Error> {
        let ops = switch_ops(ty)?;
        if past - first > 3 {
            let middle = first + (past - first) / 2;
            self.out_.emit(Op::LocalGet, &[selector.into()])?;
            self.out_.emit(
                ops.constant,
                &[switch_literal(ty, clusters[middle].lo as u64)?],
            )?;
            self.out_.emit(ops.below, &[])?;
            self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
            self.nesting_ += 1;
            self.switch_tree(clusters, first, middle, selector, ty, fallback)?;
            self.out_.emit(Op::Else, &[])?;
            self.switch_tree(clusters, middle, past, selector, ty, fallback)?;
            self.nesting_ -= 1;
            self.out_.emit(Op::End, &[])?;
            return Ok(());
        }
        for c in &clusters[first..past] {
            self.out_.emit(Op::LocalGet, &[selector.into()])?;
            self.out_
                .emit(ops.constant, &[switch_literal(ty, c.lo as u64)?])?;
            if c.lo == c.hi {
                self.out_.emit(ops.equal, &[])?;
            } else {
                self.out_.emit(ops.subtract, &[])?;
                self.out_.emit(
                    ops.constant,
                    &[switch_literal(ty, (c.hi as u64).wrapping_sub(c.lo as u64))?],
                )?;
                self.out_.emit(ops.within, &[])?;
            }
            self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
            self.nesting_ += 1;
            self.edge(self.current_block_, c.target)?;
            self.nesting_ -= 1;
            self.out_.emit(Op::End, &[])?;
        }
        self.edge(self.current_block_, fallback)
    }

    fn switch_table(
        &mut self,
        cases: &[(i64, u32)],
        targets: &[u32],
        selector: u32,
        ty: Type,
        fallback: BlockId,
    ) -> Result<(), Error> {
        let ops = switch_ops(ty)?;
        let low = cases[0].0 as u64;
        let span = (cases.last().unwrap().0 as u64).wrapping_sub(low) as u32;
        self.out_.emit(Op::LocalGet, &[selector.into()])?;
        if low != 0 {
            self.out_.emit(ops.constant, &[switch_literal(ty, low)?])?;
            self.out_.emit(ops.subtract, &[])?;
            self.out_.emit(Op::LocalTee, &[selector.into()])?;
        }
        self.out_
            .emit(ops.constant, &[switch_literal(ty, span.into())?])?;
        self.out_.emit(ops.outside, &[])?;
        self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
        self.nesting_ += 1;
        self.edge(self.current_block_, fallback)?;
        self.nesting_ -= 1;
        self.out_.emit(Op::End, &[])?;
        let count = targets.len() as u32;
        let mut depths = Vec::new();
        vector::resize(&mut depths, self.body_.blocks.len(), count)?;
        for (i, &target) in targets.iter().enumerate() {
            depths[target as usize] = i as u32;
        }
        let mut table = Vec::new();
        vector::resize(&mut table, span as usize + 2, count)?;
        for &(literal, target) in cases.iter().rev() {
            table[(literal as u64).wrapping_sub(low) as usize] = depths[target as usize];
        }
        self.branch_table(
            targets,
            &table,
            selector,
            value_type(ty)? != ValueType::I32,
            fallback,
        )
    }

    pub(super) fn indirect_jump(&mut self, inst: &Instruction) -> Result<(), Error> {
        let count = inst.extra_count;
        let mut targets = Vec::new();
        let mut depths = Vec::new();
        vector::resize(&mut depths, self.body_.blocks.len(), count)?;
        for i in 0..count {
            let target = self.body_.operands[(inst.extra_first + i) as usize].index;
            vector::push(&mut targets, target)?;
            depths[target as usize] = i;
        }
        let mut table = Vec::new();
        for label in &self.body_.code_labels {
            vector::push(&mut table, depths[label.block as usize])?;
        }
        vector::push(&mut table, count)?;
        self.value(inst.ops[0], self.program_.pointer_type())?;
        self.value(
            Value::symbol(self.body_.code_labels[0].symbol),
            self.program_.pointer_type(),
        )?;
        self.out_
            .emit(self.module_.address_op(Op::I32Sub, Op::I64Sub), &[])?;
        let selector = self.add_local(self.module_.address_type)?;
        self.out_.emit(Op::LocalSet, &[selector.into()])?;
        self.branch_table(
            &targets,
            &table,
            selector,
            self.module_.wide_addresses(),
            kNoId,
        )
    }

    fn branch_table(
        &mut self,
        targets: &[BlockId],
        table: &[u32],
        selector: u32,
        wide: bool,
        fallback: BlockId,
    ) -> Result<(), Error> {
        for _ in 0..=targets.len() {
            self.open_label(Op::Block, kNoId)?;
        }
        self.out_.emit(Op::LocalGet, &[selector.into()])?;
        if wide {
            self.out_.emit(Op::I32WrapI64, &[])?;
        }
        self.out_.emit(Op::BrTable, &[])?;
        for &depth in table {
            vector::push(&mut self.out_.operands, depth.into())?;
        }
        self.out_.instructions.last_mut().unwrap().operands.count = table.len() as u32;
        for &target in targets {
            self.close_label()?;
            self.edge(self.current_block_, target)?;
        }
        self.close_label()?;
        if fallback == kNoId {
            self.out_.emit(Op::Unreachable, &[])?;
        } else {
            self.edge(self.current_block_, fallback)?;
        }
        Ok(())
    }
}
