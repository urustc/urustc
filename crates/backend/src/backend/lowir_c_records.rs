//! Translation of dev/src/backend/lowir_c_records.cpp.

use super::allocation_cpp::Error;
use super::backend_lowir_c_module_cpp::{r#type, valid_type};
use super::backend_lowir_c_module_h::{BodyRecords, CppgmLowir, ErrorText, Record};
use super::ir_symbol_model_h::{AggregateElement, AggregateShape, CAM_VARIADIC};
use super::lowir_aggregate_shape_h::{merge_shape, scalar_element, shape};
use super::lowir_interface_h::{
    CPPGM_NO_ID, CPPGM_TYPE_OBJ, CPPGM_TYPE_RECORD, CppgmBodyCounts, CppgmField, CppgmType,
};
use super::lowir_model_h::{
    IF_SIGNATURE, Opcode, Type, TypeKind, ValueKind, defines_value, storage_bytes,
};
use super::lowir_object_classes_h::{
    AC_INTEGER, AC_MEMORY, AC_NO_CLASS, AC_SSE, AC_SSEUP, AC_X87, AC_X87UP, merged_class,
    object_classes_value,
};
use super::lowir_program_h::{ArgumentFacts, FunctionBody, SymbolKind};
use super::target_model_h::{Target, is_aarch64, needs_aggregate_shape};
use crate::compat::{algorithm::lower_bound, sort::sort, stable_sort::stable_sort, vector};

fn scalar_bytes(bits: CppgmType, target: Target) -> u64 {
    if !valid_type(bits, target) {
        return 0;
    }
    let field = r#type(bits);
    if field.is_object() || (field.kind() == TypeKind::F80 && needs_aggregate_shape(target)) {
        return 0;
    }
    storage_bytes(field)
}

fn mark(classes: &mut [u8], eightbyte: u64, cls: u8) {
    if eightbyte < 2 {
        let eightbyte = eightbyte as usize;
        classes[eightbyte] = merged_class(classes[eightbyte], cls);
    } else {
        classes[0] = AC_MEMORY;
    }
}

fn mark_scalar(classes: &mut [u8], bits: CppgmType, bytes: u64, at: u64) {
    if (at).rem_euclid(bytes) != 0 {
        classes[0] = AC_MEMORY;
        return;
    }
    match r#type(bits).kind() {
        TypeKind::F32 | TypeKind::F64 => mark(classes, at / 8, AC_SSE),
        TypeKind::F80 => {
            mark(classes, at / 8, AC_X87);
            mark(classes, at / 8 + 1, AC_X87UP);
        }
        TypeKind::V128 => {
            mark(classes, at / 8, AC_SSE);
            mark(classes, at / 8 + 1, AC_SSEUP);
        }
        _ => {
            for eightbyte in at / 8..=(at + bytes - 1) / 8 {
                mark(classes, eightbyte, AC_INTEGER);
            }
        }
    }
}

fn find_record(list: &[(u32, u32)], id: u32) -> u32 {
    let found = lower_bound(list, &(id, 0), &|entry, key| entry < key);
    match list.get(found) {
        Some(&(key, record)) if key == id => record,
        _ => CPPGM_NO_ID,
    }
}

impl CppgmLowir {
    pub fn record(
        &mut self,
        error: &mut ErrorText<'_>,
        bytes: u64,
        alignment: u32,
        stated: Option<&[CppgmField]>,
        count: u32,
    ) -> Result<CppgmType, Error> {
        {
            if !self.ready(error) {
                return Ok(0);
            }
            if bytes == 0
                || bytes >> 48 != 0
                || alignment == 0
                || (alignment & (alignment - 1)) != 0
                || alignment > (1 << 31)
                || (count != 0 && stated.is_none())
                || self.records.len() >= (u32::MAX - 1) as usize
            {
                Self::fail(error, b"invalid record type");
                return Ok(0);
            }
            let stated = stated.unwrap_or_default();
            let mut steps = Vec::new();
            vector::resize(&mut steps, count as usize, 0)?;
            for i in 0..count as usize {
                let field = stated[i];
                let mut bits = field.r#type;
                let inner = Self::resolve_record(&self.records, &mut bits);
                steps[i] = if inner != CPPGM_NO_ID {
                    r#type(bits).bytes()
                } else {
                    scalar_bytes(bits, self.program.target)
                };
                let elements = if field.count == 0 { 1 } else { field.count };
                if steps[i] == 0
                    || field.offset > bytes
                    || elements > (bytes - field.offset) / steps[i]
                {
                    Self::fail(error, b"invalid record field");
                    return Ok(0);
                }
            }
            let mut result = Record {
                object: Self::type_bits(bytes, alignment),
                first_field: self.fields.len() as u32,
                field_count: count,
                placements: CPPGM_NO_ID,
                classes: 0,
                shape: AggregateShape::default(),
            };
            if needs_aggregate_shape(self.program.target) {
                let fields = if count != 0 { stated } else { &[] };
                result.shape = Self::aggregate_shape(
                    &self.records,
                    self.program.target,
                    fields,
                    r#type(result.object),
                );
            } else if bytes <= 16 {
                if count != 0 {
                    vector::insert_copy(&mut self.fields, stated)?;
                }
                let placement = self.placements.len();
                result.placements = placement as u32;
                vector::resize(&mut self.placements, placement + 32, AC_NO_CLASS)?;
                for at in 0..=16 - bytes {
                    Self::place(
                        &self.records,
                        &self.fields,
                        &mut self.placements,
                        &result,
                        &steps,
                        at,
                        (result.placements as u64 + 2 * at) as usize,
                    );
                }
                let placements = &self.placements;
                let placement = result.placements as usize;
                result.classes =
                    object_classes_value(placements[placement], placements[placement + 1]);
            }
            vector::push(&mut self.records, result)?;
            Ok(u64::from(CPPGM_TYPE_RECORD) | ((self.records.len() - 1) as u64) << 16)
        }
    }

    fn aggregate_shape(
        records: &[Record],
        target: Target,
        fields: &[CppgmField],
        object: Type,
    ) -> AggregateShape {
        let arm = is_aarch64(target);
        let mut result = shape(AggregateElement::Empty, 0);
        let mut lanes = 0u32;
        let mut lane_size = 0u32;
        for field in fields {
            let mut bits = field.r#type;
            let record = Self::resolve_record(records, &mut bits);
            let element = scalar_element(r#type(bits).kind());
            let part = if record != CPPGM_NO_ID {
                records[record as usize].shape
            } else {
                shape(element, 1)
            };
            if part.element == AggregateElement::Empty {
                continue;
            }
            let elements = if field.count == 0 { 1 } else { field.count };
            if part.element == AggregateElement::Mixed
                || elements > u64::from(u16::MAX / part.count)
            {
                return shape(AggregateElement::Mixed, 0);
            }
            let units = elements as u32 * u32::from(part.count);
            let lane_bytes = match part.element {
                AggregateElement::F32 => 4u32,
                AggregateElement::F64 => 8,
                AggregateElement::Vector128 => 16,
                _ => 0,
            };
            if arm && lane_bytes != 0 {
                if (result.element != AggregateElement::Empty && result.element != part.element)
                    || object.bytes() > u64::from(4 * lane_bytes)
                    || field.offset % u64::from(lane_bytes) != 0
                    || storage_bytes(r#type(bits)) != u64::from(u32::from(part.count) * lane_bytes)
                    || units > 4
                {
                    return shape(AggregateElement::Mixed, 0);
                }
                lanes |= ((1 << units) - 1) << (field.offset / u64::from(lane_bytes));
                lane_size = lane_bytes;
                result = shape(part.element, 0);
            } else {
                merge_shape(&mut result, shape(part.element, units as u16));
            }
        }
        if lanes != 0 && result.element.0 > AggregateElement::Mixed.0 {
            let lanes_in_object = object.bytes() as u32 / lane_size;
            if !object.bytes().is_multiple_of(u64::from(lane_size))
                || lanes != (1 << lanes_in_object) - 1
            {
                return shape(AggregateElement::Mixed, 0);
            }
            result.count = lanes_in_object as u16;
        }
        result
    }

    fn type_bits(bytes: u64, alignment: u32) -> CppgmType {
        let mut log2 = 0;
        while (1u32 << log2) < alignment {
            log2 += 1;
        }
        u64::from(CPPGM_TYPE_OBJ) | (log2 << 8) | (bytes << 16)
    }

    fn place(
        records: &[Record],
        fields: &[CppgmField],
        placements: &mut [u8],
        record: &Record,
        steps: &[u64],
        at: u64,
        classes: usize,
    ) {
        for i in 0..record.field_count {
            let field = fields[record.first_field.wrapping_add(i) as usize];
            let mut bits = field.r#type;
            let inner = Self::resolve_record(records, &mut bits);
            let elements = if field.count == 0 { 1 } else { field.count };
            for k in 0..elements {
                let offset = at + field.offset + k * steps[i as usize];
                if inner == CPPGM_NO_ID {
                    mark_scalar(
                        &mut placements[classes..classes + 2],
                        bits,
                        steps[i as usize],
                        offset,
                    );
                } else if !offset.is_multiple_of(1u64 << r#type(bits).align_log2())
                    || placements
                        [(u64::from(records[inner as usize].placements) + 2 * offset) as usize]
                        == AC_MEMORY
                {
                    placements[classes] = AC_MEMORY;
                } else {
                    for eightbyte in 0..2 {
                        let inner_class = placements[(u64::from(records[inner as usize].placements)
                            + 2 * offset
                            + eightbyte)
                            as usize];
                        mark(
                            &mut placements[classes..classes + 2],
                            eightbyte,
                            inner_class,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn resolve_record(records: &[Record], bits: &mut CppgmType) -> u32 {
        if *bits & 0xffff != u64::from(CPPGM_TYPE_RECORD) || (*bits >> 16) >= records.len() as u64 {
            return CPPGM_NO_ID;
        }
        let record = (*bits >> 16) as u32;
        *bits = records[record as usize].object;
        record
    }

    pub(super) fn note_parameter_record(
        parameter_records: &mut Vec<u32>,
        parameter: u32,
        record: u32,
    ) -> Result<(), Error> {
        if record == CPPGM_NO_ID {
            return Ok(());
        }
        if parameter_records.len() <= parameter as usize {
            vector::resize(parameter_records, parameter.wrapping_add(1) as usize, 0)?;
        }
        parameter_records[parameter as usize] = record + 1;
        Ok(())
    }

    fn resolve_record_type(records: &[Record], t: &mut Type) -> u32 {
        let mut bits = t.0;
        let record = Self::resolve_record(records, &mut bits);
        if record != CPPGM_NO_ID {
            *t = r#type(bits);
        }
        record
    }

    pub(super) fn resolve_body_records(
        &mut self,
        symbol: u32,
        counts: &CppgmBodyCounts,
    ) -> Result<(), Error> {
        {
            if symbol as usize >= self.program.symbols.len()
                || self.program.symbols[symbol as usize].kind != SymbolKind::FunctionDefinition
            {
                return Ok(());
            }
            let function =
                &mut self.program.functions[self.program.symbols[symbol as usize].detail as usize];
            let Some(body) = function
                .body
                .get_mut()
                .filter(|body| body.construction_state == 1)
            else {
                return Ok(());
            };
            let mut found = BodyRecords::default();
            let signature = self.program.signatures[function.signature as usize];
            for i in 0..signature.parameter_count {
                let parameter = signature.first_parameter.wrapping_add(i) as usize;
                let records = &self.parameter_records;
                if parameter < records.len() && records[parameter] != 0 {
                    vector::push(&mut found.temps, (i, records[parameter] - 1))?;
                }
            }
            let instructions = counts.instructions.min(body.instructions.len() as u32);
            for id in 0..instructions {
                let inst = &mut body.instructions[id as usize];
                let record = Self::resolve_record_type(&self.records, &mut inst.r#type);
                if record != CPPGM_NO_ID && defines_value(inst.op) {
                    vector::push(&mut found.temps, (inst.result, record))?;
                }
            }
            let slots = counts.slots.min(body.slots.len() as u32);
            for id in 0..slots {
                let slot = &mut body.slots[id as usize];
                let record = Self::resolve_record_type(&self.records, &mut slot.r#type);
                if record != CPPGM_NO_ID {
                    vector::push(&mut found.slots, (id, record))?;
                }
            }
            sort(&mut found.temps, |a, b| a < b);
            if found.temps.is_empty() && found.slots.is_empty() {
                self.body_records.erase(symbol);
            } else {
                *self.body_records.subscript(symbol)? = found;
            }
        }
        Ok(())
    }

    pub(super) fn state_record_facts(&mut self) -> Result<(), Error> {
        {
            for (symbol, found) in self.body_records.iter() {
                let Some(detail) = Self::committed_body(&self.program, symbol) else {
                    continue;
                };
                let body = self.program.functions[detail]
                    .body
                    .get()
                    .expect("committed body");
                let mut derived = Vec::new();
                let mut append_fact = |inst, argument, record| -> Result<(), Error> {
                    if record == CPPGM_NO_ID {
                        return Ok(());
                    }
                    let record = self.records[record as usize];
                    if record.shape.element != AggregateElement::None {
                        vector::push(
                            &mut derived,
                            ArgumentFacts::with_shape(inst, argument, 0, record.shape),
                        )?;
                    } else if record.classes != 0 {
                        vector::push(
                            &mut derived,
                            ArgumentFacts::new(inst, argument, record.classes, TypeKind::Void),
                        )?;
                    }
                    Ok(())
                };
                let record_of = |value: &super::lowir_instruction_h::Value| {
                    if value.is(ValueKind::Temp) {
                        find_record(&found.temps, value.index)
                    } else if value.is(ValueKind::Slot) {
                        find_record(&found.slots, value.index)
                    } else {
                        CPPGM_NO_ID
                    }
                };
                for (id, inst) in body.instructions.iter().enumerate() {
                    let id = id as u32;
                    if inst.op == Opcode::VaArg {
                        append_fact(id, 0, find_record(&found.temps, inst.result))?;
                        continue;
                    }
                    if inst.op != Opcode::Call
                        || (inst.flags & IF_SIGNATURE.0 != 0
                            && inst.immediate as u64 >= self.program.signatures.len() as u64)
                        || (inst.ops[0].is(ValueKind::Symbol)
                            && inst.ops[0].index as usize >= self.program.symbols.len())
                        || inst.extra_first as usize > body.operands.len()
                        || inst.extra_count as usize
                            > body.operands.len() - inst.extra_first as usize
                    {
                        continue;
                    }
                    let Some(boundary) = self.program.call_signature(inst) else {
                        continue;
                    };
                    if boundary.boundary.arity != CAM_VARIADIC {
                        continue;
                    }
                    for argument in boundary.parameter_count..inst.extra_count {
                        append_fact(
                            id,
                            argument,
                            record_of(
                                &body.operands[inst.extra_first.wrapping_add(argument) as usize],
                            ),
                        )?;
                    }
                }
                let body = self.program.functions[detail]
                    .body
                    .get_mut()
                    .expect("committed body");
                Self::merge_facts(body, &derived)?;
            }
        }
        Ok(())
    }

    fn merge_facts(body: &mut FunctionBody, derived: &[ArgumentFacts]) -> Result<(), Error> {
        if derived.is_empty() {
            return Ok(());
        }
        let facts = &mut body.argument_facts;
        for fact in derived {
            let found = facts
                .iter_mut()
                .find(|stated| stated.call == fact.call && stated.argument == fact.argument);
            if let Some(found) = found {
                if found.classes == 0 {
                    found.classes = fact.classes;
                }
                if found.shape().element == AggregateElement::None
                    && found.r#type() == TypeKind::Void
                    && fact.shape().element != AggregateElement::None
                {
                    *found = ArgumentFacts::with_shape(
                        fact.call,
                        fact.argument,
                        found.classes,
                        fact.shape(),
                    );
                }
            } else {
                vector::push(facts, *fact)?;
            }
        }
        stable_sort(facts, |a, b| {
            a.call < b.call || (a.call == b.call && a.argument < b.argument)
        });
        Ok(())
    }
}
