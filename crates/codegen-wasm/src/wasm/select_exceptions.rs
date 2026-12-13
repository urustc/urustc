//! Translation of dev/src/wasm/select_exceptions.cpp.
use super::{
    lowir_instruction_h::{InstId, Instruction, Value, kNoId},
    lowir_program_h::Signature,
    lowir_types_h::{ExceptionAbi, Opcode, TypeKind},
    machine_exception_analysis_h::ExceptionAnalysis,
    wasm_mir_h::{CatchKind, Error, Op, RelocationKind, ValueType, block_type, value_type},
    wasm_selector_h::Selector,
};

impl Selector<'_> {
    fn exception_address(&mut self, symbol: u32, offset: i64) -> Result<(), Error> {
        self.out_.emit(Op::I32Const, &[0])?;
        self.out_
            .relocate(RelocationKind::MemoryAddressSigned, symbol, 0, offset)?;
        Ok(())
    }

    fn exception_select(&mut self, index: u32) -> Result<(), Error> {
        let tables = &self.exceptions_.unwrap().layout.tables;
        let landing = &tables.landings[index as usize];
        self.out_.emit(Op::I32Const, &[0])?;
        self.out_
            .emit(Op::LocalSet, &[self.exception_selector_.into()])?;
        for k in (0..landing.map_count).rev() {
            let pair = (landing.map_first + 2 * k) as usize;
            self.out_
                .emit(Op::I32Const, &[tables.map[pair + 1] as i64 as u64])?;
            self.out_
                .emit(Op::LocalGet, &[self.exception_selector_.into()])?;
            self.out_
                .emit(Op::LocalGet, &[self.exception_filter_.into()])?;
            self.out_
                .emit(Op::I32Const, &[tables.map[pair] as i64 as u64])?;
            self.out_.emit(Op::I32Eq, &[])?;
            self.out_.emit(Op::Select, &[])?;
            self.out_
                .emit(Op::LocalSet, &[self.exception_selector_.into()])?;
        }
        Ok(())
    }

    fn exception_snapshot(&mut self, landing: u32, restore: bool) -> Result<(), Error> {
        let current = [
            self.exception_reference_,
            self.exception_pointer_,
            self.exception_filter_,
            self.exception_selector_,
            self.exception_high_,
        ];
        let count = if self.exception_high_ == kNoId { 4 } else { 5 };
        for (k, &local) in current[..count].iter().enumerate() {
            self.out_.emit(
                Op::LocalGet,
                &[if restore {
                    self.exception_contexts_[landing as usize] + k as u32
                } else {
                    local
                }
                .into()],
            )?;
            self.out_.emit(
                Op::LocalSet,
                &[if restore {
                    local
                } else {
                    self.exception_contexts_[landing as usize] + k as u32
                }
                .into()],
            )?;
        }
        Ok(())
    }

    fn restore_exception_context(&mut self) -> Result<(), Error> {
        let analysis = &self.exceptions_.unwrap().layout.analysis;
        let context = analysis.contexts()[self.current_inst_ as usize];
        if context != kNoId {
            let landing = analysis.eh_landing_index_[context as usize];
            if landing != kNoId {
                self.exception_snapshot(landing, true)?;
            }
        }
        Ok(())
    }

    fn exception_match(&mut self, landing: u32) -> Result<(), Error> {
        let plan = self.exceptions_.unwrap();
        if self.module_.exception_abi != ExceptionAbi::Cxx {
            let entry = &plan.layout.tables.landings[landing as usize];
            let mut selector = 0;
            for k in 0..entry.count {
                let filter = plan.layout.tables.filters[(entry.first + k) as usize];
                if filter != 0 {
                    selector = filter;
                    break;
                }
            }
            self.out_.emit(Op::I32Const, &[selector as i64 as u64])?;
            self.out_
                .emit(Op::LocalSet, &[self.exception_filter_.into()])?;
            self.exception_select(landing)?;
            self.exception_snapshot(landing, false)?;
            return Ok(());
        }
        self.exception_address(self.module_.exception_context, 0)?;
        self.out_.emit(Op::I32Const, &[landing.into()])?;
        self.out_.emit(Op::I32Store, &[2, 0])?;
        self.exception_address(self.module_.exception_context, 4)?;
        self.exception_address(plan.lsda_symbol, 0)?;
        self.out_.emit(Op::I32Store, &[2, 0])?;
        self.out_
            .emit(Op::LocalGet, &[self.exception_pointer_.into()])?;
        self.out_.emit(
            Op::Call,
            &[self.module_.function_indices[self.module_.personality_symbol as usize].into()],
        )?;
        self.out_.relocate(
            RelocationKind::FunctionIndex,
            self.module_.personality_symbol,
            0,
            0,
        )?;
        self.out_.emit(Op::Drop, &[])?;
        self.exception_address(self.module_.exception_context, 8)?;
        self.out_.emit(Op::I32Load, &[2, 0])?;
        self.out_
            .emit(Op::LocalSet, &[self.exception_filter_.into()])?;
        self.exception_select(landing)?;
        self.exception_snapshot(landing, false)
    }

    fn save_exception_stack(&mut self) -> Result<(), Error> {
        self.out_.emit(Op::GlobalGet, &[0])?;
        self.out_
            .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        self.out_
            .emit(Op::LocalSet, &[self.exception_stack_.into()])?;
        Ok(())
    }

    fn begin_exception_call(&mut self) -> Result<(), Error> {
        self.out_.emit(Op::Block, &[block_type(ValueType::Void)])?;
        self.nesting_ += 1;
        self.out_
            .emit(Op::Block, &[self.module_.exception_pair_type.into()])?;
        self.out_.relocate(
            RelocationKind::TypeIndex,
            self.module_.exception_pair_type,
            0,
            0,
        )?;
        self.nesting_ += 1;
        self.out_.emit(
            Op::TryTable,
            &[
                block_type(ValueType::Void),
                1,
                CatchKind::TagRef.0.into(),
                0,
                0,
            ],
        )?;
        self.out_.relocate(
            RelocationKind::TagIndex,
            self.module_.exception_tag_symbol,
            3,
            0,
        )?;
        self.nesting_ += 1;
        Ok(())
    }

    fn end_exception_call(&mut self, landing: u32) -> Result<(), Error> {
        self.out_.emit(Op::End, &[])?;
        self.nesting_ -= 1;
        self.out_.emit(Op::Br, &[1])?;
        self.out_.emit(Op::End, &[])?;
        self.nesting_ -= 1;
        self.out_
            .emit(Op::LocalSet, &[self.exception_reference_.into()])?;
        if self.exception_high_ != kNoId {
            self.out_
                .emit(Op::LocalSet, &[self.exception_high_.into()])?;
        }
        self.out_
            .emit(Op::LocalSet, &[self.exception_pointer_.into()])?;
        self.out_
            .emit(Op::LocalGet, &[self.exception_stack_.into()])?;
        self.out_.emit(Op::GlobalSet, &[0])?;
        self.out_
            .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        self.exception_match(landing)?;
        self.edge(
            self.current_block_,
            self.exceptions_.unwrap().layout.landing_blocks[landing as usize],
        )?;
        self.out_.emit(Op::End, &[])?;
        self.nesting_ -= 1;
        Ok(())
    }

    pub(super) fn exception_call(
        &mut self,
        inst: &Instruction,
        signature: Option<&Signature>,
        landing: u32,
    ) -> Result<(), Error> {
        self.save_exception_stack()?;
        self.begin_exception_call()?;
        if let Some(signature) = signature {
            self.call_body(inst, signature)?;
        } else {
            self.exception_throw(inst)?;
        }
        self.end_exception_call(landing)
    }

    pub(super) fn grouped_exception_calls(&mut self, first: InstId) -> Result<InstId, Error> {
        let sites = &self.exceptions_.unwrap().layout.analysis.eh_sites_;
        let body = self.body_;
        let site = sites[first as usize];
        let matches = |i: InstId| {
            i != kNoId
                && sites[i as usize] == site
                && body.instructions[i as usize].op == Opcode::Call
        };
        if site == 0 || !matches(body.instructions[first as usize].next) {
            return Ok(first);
        }

        self.out_.location = body.instructions[first as usize].location;
        self.begin_exception_call()?;
        let mut next = first;
        loop {
            self.current_inst_ = next;
            let inst = &body.instructions[next as usize];
            self.out_.location = inst.location;
            self.save_exception_stack()?;
            self.call(inst, true)?;
            next = inst.next;
            if !matches(next) {
                break;
            }
        }
        self.end_exception_call(site - 1)?;
        Ok(next)
    }

    fn exception_resume(&mut self, site: u32) -> Result<(), Error> {
        self.restore_exception_context()?;
        if site != 0 && site != ExceptionAnalysis::kResumeTerminal {
            let landing =
                self.exceptions_.unwrap().layout.analysis.eh_landing_index_[(site - 1) as usize];
            self.exception_match(landing)?;
            self.edge(self.current_block_, self.body_.layout[(site - 1) as usize])?;
        } else {
            self.restore_stack()?;
            self.out_
                .emit(Op::LocalGet, &[self.exception_reference_.into()])?;
            self.out_.emit(Op::ThrowRef, &[])?;
        }
        Ok(())
    }

    pub(super) fn exception_instruction(&mut self, inst: &Instruction) -> Result<bool, Error> {
        match inst.op {
            Opcode::EhTry | Opcode::EhCleanup | Opcode::EhCatch | Opcode::EhFilter => {}
            Opcode::EhEnd => self.restore_exception_context()?,
            Opcode::EhCatchAll => {
                if self.exceptions_.is_some_and(|plan| {
                    plan.active && plan.layout.analysis.eh_sites_[self.current_inst_ as usize] != 0
                }) {
                    self.out_.emit(Op::I32Const, &[inst.immediate as u64])?;
                    self.out_
                        .emit(Op::LocalGet, &[self.exception_selector_.into()])?;
                    self.out_
                        .emit(Op::LocalGet, &[self.exception_selector_.into()])?;
                    self.out_.emit(Op::I32Eqz, &[])?;
                    self.out_.emit(Op::Select, &[])?;
                    self.out_
                        .emit(Op::LocalSet, &[self.exception_selector_.into()])?;
                }
            }
            Opcode::Exception => {
                self.restore_exception_context()?;
                self.exception_value(inst.r#type)?;
                if inst.r#type.kind() == TypeKind::I128 {
                    self.store_wide(Value::temp(inst.result))?;
                } else {
                    self.out_
                        .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
                }
            }
            Opcode::ExceptionSelector => {
                self.restore_exception_context()?;
                self.out_
                    .emit(Op::LocalGet, &[self.exception_selector_.into()])?;
                if value_type(self.body_.temps[inst.result as usize].r#type)? == ValueType::I64 {
                    self.out_.emit(Op::I64ExtendI32S, &[])?;
                }
                self.out_
                    .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
            }
            Opcode::Throw => {
                let site = self.exceptions_.unwrap().layout.analysis.eh_sites_
                    [self.current_inst_ as usize];
                if site != 0 {
                    self.exception_call(inst, None, site - 1)?;
                } else {
                    self.exception_throw(inst)?;
                }
            }
            Opcode::Resume => self.exception_resume(
                self.exceptions_.unwrap().layout.analysis.eh_sites_[self.current_inst_ as usize],
            )?,
            Opcode::Jump => {
                let Some(plan) = self.exceptions_.filter(|plan| plan.active) else {
                    return Ok(false);
                };
                let site = plan.layout.analysis.eh_sites_[self.current_inst_ as usize];
                if site == 0 {
                    return Ok(false);
                }
                self.exception_resume(site)?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
