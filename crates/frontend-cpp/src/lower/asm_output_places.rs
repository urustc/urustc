//! Translation of dev/src/lower/asm_output_places.cpp.
#![forbid(unsafe_code)]
use super::aggregate_lowering_cpp::{AsmCaptureDesignator, AsmCaseCapture};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{Place, RValue};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::Value;
use super::lowir_local_model_h::BlockKind;
use super::lowir_types_h::{Opcode, Type, TypeKind};
use super::statement_lowering_cpp::{AsmEmission, CompletedAsmCapture};
use crate::compat::vector;

impl<'op, 'p, 'a, 'u> AsmCaptureDesignator<'op, 'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn capture_asm_designator(self) -> Result<RValue, EmissionFailure> {
        let pending = if self.is_assignment() {
            self.push_assignment()?
        } else {
            self.push_prefix()?
        };
        pending.lower()
    }
}

impl<'op, 'p, 'a, 'u> AsmCaseCapture<'op, 'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn capture_asm_case(mut self) -> Result<RValue, EmissionFailure> {
        for i in (0..self.capture().pending.len()).rev() {
            self.replay_pending(i)?;
        }
        let mut target = self.prepare_case()?;
        target.without_known_address();
        let lowering = self.lowering();
        let mut pointer: Place = crate::compat::zeroed::zeroed();
        pointer.storage = self.capture().pointer_slot;
        let pointer_type = lowering.program_.pointer_type();
        let address = lowering.address_of(self.place())?;
        lowering.store(
            pointer_type,
            &RValue {
                value: address,
                r#type: pointer_type,
            },
            &pointer,
        )?;
        let mut selector: Place = crate::compat::zeroed::zeroed();
        selector.storage = self.capture().selector_slot;
        let i32_type = Type::scalar(TypeKind::I32);
        let ordinal = lowering.integer(i32_type, self.capture().cases.len() as u64)?;
        lowering.store(i32_type, &ordinal, &selector)?;
        let (target_place, target_type) = target.storage();
        self.publish_case(target)?;
        if !self.capture().read {
            return Ok(self.capture().empty);
        }
        self.read_case(target_type, &target_place)
    }
}

impl<'p, 'a, 'u, 'id> AsmEmission<'p, 'a, 'u, 'id> {
    fn write_asm_case(
        &self,
        capture: &CompletedAsmCapture<'_, 'u, 'id>,
        i: usize,
        address: Value,
        value: &RValue,
    ) -> Result<(), EmissionFailure> {
        let target = &capture.record().cases[i];
        let mut destination = target.place;
        destination.storage = address;
        if let Some(field) = capture.field(i) {
            self.write_completed_field(field, &destination, value)?;
        } else {
            self.lowering().store(target.r#type, value, &destination)?;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn finish_output(
        &self,
        capture: CompletedAsmCapture<'_, 'u, 'id>,
    ) -> Result<(), EmissionFailure> {
        let lowering = self.lowering();
        let record = capture.record();
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = record.result_slot;
        let value = lowering.load(record.empty.r#type, &result)?;
        let mut pointer: Place = crate::compat::zeroed::zeroed();
        pointer.storage = record.pointer_slot;
        let address = lowering
            .load(lowering.program_.pointer_type(), &pointer)?
            .value;
        if record.cases.len() == 1 {
            return self.write_asm_case(&capture, 0, address, &value);
        }
        let mut selector: Place = crate::compat::zeroed::zeroed();
        selector.storage = record.selector_slot;
        let selected = lowering.load(Type::scalar(TypeKind::I32), &selector)?;
        let end = lowering.new_block(BlockKind::CondEnd)?;
        let mut blocks = Vec::new();
        let mut cases = Vec::new();
        for i in 0..record.cases.len() {
            let block = lowering.new_block(BlockKind::SwitchCase)?;
            vector::push(&mut blocks, block)?;
            let ordinal = lowering.integer(selected.r#type, i as u64)?.value;
            vector::push(&mut cases, ordinal)?;
            vector::push(&mut cases, Value::block(block))?;
        }
        let mut dispatch = make_instruction(Opcode::Switch, Type::scalar(TypeKind::Void));
        dispatch.ops[0] = selected.value;
        dispatch.ops[1] = Value::block(blocks[0]);
        dispatch.extra_first = lowering.builder_.add_operands(&cases)?;
        dispatch.extra_count = cases.len() as u32;
        lowering.terminate(&dispatch)?;
        for (i, block) in blocks.into_iter().enumerate() {
            lowering.place(block)?;
            self.write_asm_case(&capture, i, address, &value)?;
            lowering.jump(end)?;
        }
        lowering.place(end)
    }
}
