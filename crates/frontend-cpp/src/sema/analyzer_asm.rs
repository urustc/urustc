//! Translation of dev/src/sema/analyzer_asm.cpp.
#![forbid(unsafe_code)]
use super::analyzer_bodies_cpp::asm_analysis::{Query, Text};
use super::analyzer_h::AnalyzerFailure;
use super::asm_model_h::*;
use super::assembly_module_text_h::{ModuleError, ModuleErrorKind};
use super::assembly_packet_h::{GnuOperand, InputConstant, PacketBuilder, gnu_packet};
use super::constant_values_h::{ConstValueDraft, ValueKind};
use super::conversions_h::IsScalar;
use super::entity_records_h::VariableEntity;
use super::expression_facts_h::{ExprFacts, ValueCategory, kBitField};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::semantic_types_h::{TypeKind, kConst, kVolatile};
use crate::compat::node::Must as _;
use crate::compat::{byte_string::ByteString, vector};
use std::{ffi::CStr, ptr};

fn LiteralText(text: Text<'_, '_>, out: &mut ByteString) -> Result<bool, AnalyzerFailure> {
    let mut units = Vec::new();
    if !text.decode(&mut units)? || units.is_empty() {
        return Ok(false);
    }
    out.erase_suffix(0);
    for unit_entry in units[..units.len() - 1].iter() {
        crate::compat::cpp_try!(out.push_back(*unit_entry as u8));
    }
    Ok(true)
}

fn writable_array_operand(facts: &ExprFacts) -> bool {
    if facts.category() != ValueCategory::LValue {
        return false;
    }
    let mut ty = facts.r#type.get().must();
    if ty.kind != TypeKind::Array {
        return false;
    }
    while ty.kind == TypeKind::Array {
        ty = ty.element_type().must();
    }
    ty.cv & kConst == 0
}

fn prepare_operands<'arena>(
    query: &Query<'_, 'arena, '_>,
    source_operands: &[GnuOperand],
    packet: &mut PacketBuilder,
    addresses: &mut Vec<ConstValueDraft<'arena>>,
) -> Result<Option<&'static CStr>, AnalyzerFailure> {
    vector::resize(
        &mut packet.constants,
        packet.operands.len(),
        InputConstant::default(),
    )?;
    vector::resize(addresses, packet.operands.len(), ConstValueDraft::zero())?;
    let stmt = query.statement();
    let mut captured_outputs = false;
    for i in 0..stmt.outputs.len() {
        captured_outputs =
            captured_outputs || query.operand(i, true).facts().get().flags() & kBitField != 0;
    }
    for i in 0..stmt.outputs.len().wrapping_add(stmt.inputs.len()) {
        let operand = &mut packet.operands[i as usize];
        let written_output = i < stmt.outputs.len();
        let arg = query.operand(
            if written_output {
                i
            } else {
                i - stmt.outputs.len()
            },
            written_output,
        );
        let mut locations = 0;
        for j in 0..u32::from(operand.alternative_count) {
            let alternative =
                packet.alternatives[operand.first_alternative.wrapping_add(j) as usize];
            locations |= alternative.locations;
            if alternative.matching != kNoId {
                locations |= AL_REGISTER;
            }
        }
        let output = operand.flags & AO_WRITE != 0;
        if output && arg.facts().ty().get().kind == TypeKind::Array && locations != AL_MEMORY {
            return Ok(Some(c"assembly array output requires a memory constraint"));
        }
        if output
            && (arg.facts().get().flags() & kBitField != 0
                || (captured_outputs && locations & AL_REGISTER != 0))
        {
            operand.flags |= AO_NO_MEMORY;
        }
        let constant = &mut packet.constants[i as usize];
        if !output && locations & AL_IMMEDIATE != 0 {
            let value = query.immediate(arg, &mut constant.bits.high)?;
            constant.present = value.is_some();
            if let Some((value, ty)) = value {
                constant.bits.low = value.bits;
                let mut mode = IntegralKind::new(0, false, false, false);
                let bits = if IntegralKindOf(ty.get(), &mut mode) {
                    mode.bits
                } else {
                    0
                };
                if bits != 0 && bits <= 64 {
                    if bits < 64 {
                        let sign = 1u64 << (bits - 1);
                        constant.bits.low =
                            ((constant.bits.low & ((sign << 1) - 1)) ^ sign).wrapping_sub(sign);
                    }
                    constant.bits.high = if (constant.bits.low as i64) < 0 {
                        u64::MAX
                    } else {
                        0
                    };
                }
            }
        }
        if !output
            && !constant.present
            && locations & AL_SYMBOL != 0
            && let Some(value) = query.symbol(arg)?
        {
            addresses[i as usize] = value;
        }
        let symbol = addresses[i as usize].kind == ValueKind::Pointer;
        let facts = arg.facts();
        let addressable =
            facts.get().category() == ValueCategory::LValue && facts.get().flags() & kBitField == 0;
        operand.input_storage = operand.flags & AO_READ != 0
            && locations & AL_MEMORY != 0
            && operand.flags & AO_NO_MEMORY == 0
            && addressable
            && !constant.present
            && !symbol;
        let ty = facts.ty().unqualified().get();
        let bits = source_operands[i as usize].bits;
        let integer_sized_record = query.c_source()
            && ty.kind == TypeKind::Class
            && (8..=64).contains(&bits)
            && bits & (bits - 1) == 0;
        let array_address = !output && ty.kind == TypeKind::Array && !operand.input_storage;
        let scalar = IsScalar(ty)
            || matches!(ty.kind, TypeKind::Vector | TypeKind::Function)
            || integer_sized_record
            || array_address;
        if !scalar && !symbol && (locations & AL_MEMORY == 0 || !addressable) {
            return Ok(Some(
                c"assembly operand requires scalar/vector data or addressable memory",
            ));
        }
        if !output
            && !constant.present
            && !symbol
            && !operand.input_storage
            && locations & (AL_REGISTER | AL_IMMEDIATE | AL_SYMBOL) == 0
        {
            return Ok(Some(c"assembly operand requires addressable memory"));
        }
        if locations & AL_MEMORY != 0 {
            let mut effect = packet.definition.memory.0;
            if operand.flags & AO_READ != 0 {
                effect |= Memory::Read.0;
            }
            if output {
                effect |= Memory::Write.0;
            }
            packet.definition.memory = Memory(effect);
        }
    }
    Ok(None)
}

#[inline(never)]
pub(super) fn asm_statement(query: &Query<'_, '_, '_>) -> Result<(), AnalyzerFailure> {
    let stmt = query.statement();
    if stmt.is_goto {
        if stmt.labels.empty() {
            return Err(query.error(stmt.base_.location, c"asm goto requires outgoing labels"));
        }
        for i in 0..stmt.labels.len() {
            query.visit_label(query.label(i))?;
        }
    }
    if query.defer_operands() {
        for i in 0..stmt.outputs.len() {
            query.visit_operand(query.operand(i, true))?;
        }
        for i in 0..stmt.inputs.len() {
            query.visit_operand(query.operand(i, false))?;
        }
        return Ok(());
    }
    let mut text = ByteString::new();
    if !LiteralText(query.text(), &mut text)? {
        return Err(query.error(
            stmt.base_.location,
            c"assembly template requires an ordinary string literal",
        ));
    }
    let mut operands: Vec<GnuOperand> = Vec::new();
    let mut register_outputs = [ptr::null::<VariableEntity>(); 32];
    // Read a slot only after the corresponding variable was recorded.
    let mut register_output_indices = [0u32; 32];
    let count = stmt.outputs.len().wrapping_add(stmt.inputs.len());
    for i in 0..count {
        let output = i < stmt.outputs.len();
        let source = query.operand(if output { i } else { i - stmt.outputs.len() }, output);
        let mut operand = GnuOperand::default();
        operand.output = output;
        if let Some(name) = source.name() {
            operand.name.assign(name)?;
        }
        for prior in &operands {
            if !operand.name.is_empty() && prior.name.as_bytes() == operand.name.as_bytes() {
                return Err(query.error(source.location(), c"duplicate named assembly operand"));
            }
        }
        if !LiteralText(source.constraint(), &mut operand.constraint)? {
            return Err(query.error(
                source.location(),
                c"assembly constraint requires an ordinary string literal",
            ));
        }
        let Some(facts) = query.typed(source)? else {
            return Ok(());
        };
        if output && !query.modifiable(facts) && !writable_array_operand(facts.get()) {
            return Err(query.error(
                source.location(),
                c"assembly output requires a modifiable lvalue",
            ));
        }
        let mut ty = facts.ty().unqualified();
        if !output && ty.get().kind == TypeKind::Function {
            ty = query.pointer(ty)?;
        }
        let mut flag_kind = IntegralKind::new(0, false, false, false);
        if operand.constraint.as_bytes().starts_with(b"=@cc")
            && !IntegralKindOf(ty.get(), &mut flag_kind)
        {
            return Err(query.error(
                source.location(),
                c"assembly flag output requires an integer type",
            ));
        }
        let mut bytes = 0;
        let mut alignment = 0;
        if !query.sized(ty, &mut bytes, &mut alignment, source.location())? {
            return Err(query.error(
                source.location(),
                c"assembly operand has incomplete or unsupported size",
            ));
        }
        operand.bits = if bytes <= u64::from(u16::MAX / 8) {
            (bytes * 8) as u32
        } else {
            0
        };
        operand.is_volatile = facts.ty().get().cv & kVolatile != 0;
        if let Some(variable) = facts.variable() {
            operand.fixed_gpr = variable.asm_gpr();
            let variable = ptr::from_ref(variable);
            if operand.fixed_gpr != 0 {
                let reg = usize::from(operand.fixed_gpr - 1);
                if output {
                    register_outputs[reg] = variable;
                    register_output_indices[reg] = i;
                } else if register_outputs[reg] == variable {
                    operand.fixed_output = register_output_indices[reg];
                }
            }
        }
        if !output && (IsScalar(ty.get()) || ty.get().kind == TypeKind::Vector) {
            query.convert(source, ty)?;
        }
        vector::push_with(&mut operands, || -> Result<_, AnalyzerFailure> {
            Ok(GnuOperand {
                name: ByteString::from_bytes(operand.name.as_bytes())?,
                constraint: ByteString::from_bytes(operand.constraint.as_bytes())?,
                bits: operand.bits,
                fixed_output: operand.fixed_output,
                fixed_gpr: operand.fixed_gpr,
                output: operand.output,
                label: operand.label,
                is_volatile: operand.is_volatile,
            })
        })?;
    }
    for i in 0..stmt.labels.len() {
        let target = query.label(i);
        let mut label = GnuOperand::default();
        label.label = true;
        label.name.assign(target.name())?;
        for prior in &operands {
            if prior.name.as_bytes() == label.name.as_bytes() {
                return Err(query.error(
                    target.location(),
                    c"duplicate assembly operand or label name",
                ));
            }
        }
        vector::push_with(&mut operands, || -> Result<_, AnalyzerFailure> {
            Ok(GnuOperand {
                name: ByteString::from_bytes(label.name.as_bytes())?,
                constraint: ByteString::new(),
                bits: label.bits,
                fixed_output: label.fixed_output,
                fixed_gpr: label.fixed_gpr,
                output: label.output,
                label: label.label,
                is_volatile: label.is_volatile,
            })
        })?;
    }
    let mut clobbers = Vec::new();
    for i in 0..stmt.clobbers.len() {
        let mut name = ByteString::new();
        if !LiteralText(query.clobber(i), &mut name)? {
            return Err(query.error(
                stmt.base_.location,
                c"assembly clobber requires an ordinary string literal",
            ));
        }
        vector::push_string_copy(&mut clobbers, &name)?;
    }
    // Declare the builder before addresses, matching the C++ unwind order.
    let mut built;
    let mut addresses = Vec::new();
    built = match gnu_packet(
        &text,
        &operands,
        &clobbers,
        stmt.is_volatile || stmt.is_goto,
        !stmt.is_extended,
        query.architecture(),
    )
    .map_err(super::assembly_module_text_h::ModuleError::into_kind)
    {
        Ok(built) => built,
        Err(ModuleErrorKind::Assembly(failure)) => {
            return Err(query.assembly_error(stmt.base_.location, &failure.message)?);
        }
        Err(ModuleErrorKind::Allocation(failure)) => return Err(failure.into()),
        Err(ModuleErrorKind::String(failure)) => return Err(failure.into()),
        Err(ModuleErrorKind::Native(failure)) => {
            use super::allocation_cpp::{Error, ErrorKind};
            return Err(match failure.into_kind() {
                ErrorKind::Allocation(error) => error.into(),
                ErrorKind::String(error) => error.into(),
                ErrorKind::Backend(error) => AnalyzerFailure::Length(error.0),
                ErrorKind::Internal(error) => AnalyzerFailure::Internal(error),
            });
        }
    };
    if let Some(message) = prepare_operands(query, &operands, &mut built, &mut addresses)? {
        return Err(query.error(stmt.base_.location, message));
    }
    query.publish(&built, &addresses)
}
