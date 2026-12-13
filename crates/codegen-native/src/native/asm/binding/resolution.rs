//! Translation of dev/src/native/asm/binding.cpp.
use super::{
    allocation_cpp::Error,
    asm_model_h::*,
    asm_registers_cpp::register_name,
    assembly_module_text_h::{
        ModuleError, ModuleErrorKind, ModuleLine, append_module_line, append_symbol_use,
        module_lines,
    },
    assembly_parser_h::{Instruction, LabelUse, Operand, OperandKind, SymbolUse, Syntax, parse},
    backend_error_h::BackendError,
    lowir_assembly_h::{AssemblyModule, AssemblyTemplate},
    lowir_instruction_h::Value,
    lowir_program_h::{FunctionBody, Program},
    lowir_types_h::{Type, TypeKind, integer_bits},
    mir_h::{RBP, RSP, Reg, is_gpr, kAllXmms, kCallerSavedGprs, kNoReg},
    native_asm_binding_h::{
        AssemblyPlan, UnwindCall, append_assembly_exits, wide_assembly_operand,
    },
    native_asm_constraints_h::*,
    native_asm_environment_h::{AssemblyEnvironment, EnvironmentError},
    native_asm_inline_module_h::{
        build_inline_module, build_inline_module_instructions, inline_has_sections,
        inline_has_symbol_names,
    },
    target_h::Target,
    target_model_h::is_i386,
};
use crate::compat::{byte_string::ByteString, decimal, shared::Shared, vector};

fn unsupported<T>(what: &[u8]) -> Result<T, Error> {
    let mut message = ByteString::from_bytes(b"assembly capability is not implemented yet: ")?;
    message.append(what)?;
    Err(BackendError::from_string(message.as_bytes())?.into())
}

fn physical(reg: &Register) -> Result<Reg, Error> {
    let key = assembly_register_key(reg);
    if key == kNoReg {
        return unsupported(b"this register bank or extension");
    }
    Ok(key)
}

fn width(ty: Type) -> u32 {
    if wide_assembly_operand(ty) {
        return ty.bytes() as u32 * 8;
    }
    if ty.kind() == TypeKind::V128 {
        return 128;
    }
    if ty.kind() == TypeKind::F32 {
        return 32;
    }
    if ty.kind() == TypeKind::F64 {
        return 64;
    }
    if ty.is_pointer() {
        return 8 * ty.pointer_bytes();
    }
    8.max(integer_bits(ty.kind()))
}

fn register_operand(operand: &Operand, number: Reg) -> bool {
    operand.kind == OperandKind::Register
        && operand.reg.bank == RegisterBank::Gpr
        && operand.reg.number == number
}

fn stack_change(inst: &Instruction) -> Result<i64, Error> {
    let name = inst.mnemonic.as_bytes();
    let ops = &inst.operands;
    if ops.len() == 2
        && register_operand(&ops[0], RSP)
        && ops[0].reg.bits == 64
        && ops[1].kind == OperandKind::Immediate
        && ops[1].immediate <= i32::MAX as u64
    {
        if matches!(name, b"sub" | b"subq") {
            return Ok(ops[1].immediate as i64);
        }
        if matches!(name, b"add" | b"addq") {
            return Ok(-(ops[1].immediate as i64));
        }
    }
    for operand in ops {
        if register_operand(operand, RSP) || register_operand(operand, RBP) {
            return unsupported(
                b"unwinding assembly with an untracked stack or frame register operation",
            );
        }
    }
    if matches!(name, b"push" | b"pushq" | b"pop" | b"popq") {
        if ops.len() != 1
            || (ops[0].bits != 0 && ops[0].bits != 64)
            || (ops[0].kind == OperandKind::Register && ops[0].reg.bits != 64)
        {
            return unsupported(b"unwinding assembly with a non-word stack operation");
        }
        return Ok(if name[1] == b'u' { 8 } else { -8 });
    }
    if matches!(name, b"enter" | b"leave")
        || name.starts_with(b"ret")
        || name.starts_with(b"iret")
        || name.starts_with(b"push")
        || name.starts_with(b"pop")
    {
        return unsupported(b"unwinding assembly with an untracked stack instruction");
    }
    Ok(0)
}

fn plan_unwinding_calls(
    plan: &mut AssemblyPlan,
    definition: &AssemblyTemplate,
) -> Result<(), Error> {
    let instructions = &plan.instructions;
    let mut depth = Vec::new();
    vector::assign(&mut depth, instructions.len() + 1, -1i64)?;
    let mut work = Vec::new();
    let enter = |depth: &mut [i64], work: &mut Vec<u32>, i: u32, stack: i64| -> Result<(), Error> {
        let index = i as usize;
        if stack < 0 || stack > i64::from(i32::MAX) || (index == instructions.len() && stack != 0) {
            return unsupported(b"unwinding assembly with an unbalanced stack");
        }
        if depth[index] == -1 {
            depth[index] = stack;
            if index < instructions.len() {
                vector::push(work, i)?;
            }
        } else if depth[index] != stack {
            return unsupported(b"unwinding assembly with conflicting stack depths");
        }
        Ok(())
    };
    enter(&mut depth, &mut work, 0, 0)?;
    let mut next = 0;
    while next < work.len() {
        let i = work[next];
        next += 1;
        let inst = &instructions[i as usize];
        let name = inst.mnemonic.as_bytes();
        let stack = depth[i as usize];
        if inst.data {
            return unsupported(b"unwinding assembly with executable data");
        }
        if inst.label || inst.alignment != 0 {
            enter(&mut depth, &mut work, i + 1, stack)?;
            continue;
        }
        if matches!(name, b"call" | b"callq") {
            if inst.operands.len() != 1
                || inst.operands[0].kind == OperandKind::Label
                || stack & 15 != 0
                || definition.base_.properties & AP_STACK == 0
            {
                return unsupported(
                    b"unwinding assembly call requires an ABI call and an aligned stack",
                );
            }
            vector::push(
                &mut plan.unwind_calls,
                UnwindCall {
                    instruction: i,
                    stack: stack as u32,
                },
            )?;
        }
        if name.first() == Some(&b'j') || name.starts_with(b"loop") {
            if inst.operands.len() != 1
                || inst.operands[0].kind != OperandKind::Label
                || inst.operands[0].external_label
                || inst.operands[0].label as usize >= instructions.len()
            {
                return unsupported(b"unwinding assembly with a nonlocal jump");
            }
            enter(&mut depth, &mut work, inst.operands[0].label, stack)?;
            if matches!(name, b"jmp" | b"jmpq") {
                continue;
            }
        }
        enter(&mut depth, &mut work, i + 1, stack + stack_change(inst)?)?;
    }
    plan.unwind_calls
        .sort_unstable_by_key(|call| call.instruction);
    Ok(())
}

fn expand_symbol(
    source: &mut ByteString,
    symbols: &mut Vec<SymbolUse>,
    reference: SymbolReference,
    dialect: Dialect,
    immediate: bool,
    memory: bool,
    address_bits: u32,
) -> Result<(), Error> {
    if immediate && dialect == Dialect::Att {
        source.push_back(b'$')?;
    }
    if memory && dialect == Dialect::Intel {
        source.append(if address_bits == 64 { b"[rip + " } else { b"[" })?;
    }
    append_symbol_use(source, symbols, reference)?;
    if memory && dialect == Dialect::Intel {
        source.push_back(b']')?;
    } else if memory && address_bits == 64 {
        source.append(b"(%rip)")?;
    }
    Ok(())
}

fn expand(
    source: &mut ByteString,
    module: &AssemblyModule,
    definition: &AssemblyTemplate,
    plan: &AssemblyPlan,
    symbols: &mut Vec<SymbolUse>,
    labels: &mut Vec<LabelUse>,
    address_bits: u32,
) -> Result<(), Error> {
    let definition = &definition.base_;
    for i in 0..definition.piece_count {
        let piece = &module.pieces[(definition.first_piece + i) as usize];
        if piece.kind == PieceKind::Text {
            let first = piece.first as usize;
            let text = module.text.as_bytes();
            source.append(&text[first..first + (piece.count as usize).min(text.len() - first)])?;
            continue;
        }
        if piece.kind == PieceKind::Unique {
            source.push_back(b'0')?;
            continue;
        }
        let operand = piece.operand as usize;
        if piece.format == Format::Suffix {
            let bits = if piece.bits != 0 {
                u32::from(piece.bits)
            } else {
                width(module.operands[(definition.first_operand + piece.operand) as usize].r#type)
            };
            let kind = module.operands[(definition.first_operand + piece.operand) as usize]
                .r#type
                .kind();
            let suffix = match kind {
                TypeKind::F32 => b's',
                TypeKind::F64 => b'l',
                TypeKind::F80 => b't',
                _ => match bits {
                    8 => b'b',
                    16 => b'w',
                    32 => b'l',
                    64 => b'q',
                    _ => 0,
                },
            };
            if suffix == 0 {
                return Err(
                    BackendError::from_cstr(c"invalid assembly mnemonic width modifier")?.into(),
                );
            }
            source.push_back(suffix)?;
            continue;
        }
        if plan.base_.locations[operand] == AL_LABEL {
            if piece.format != Format::Default && piece.format != Format::Label {
                return unsupported(b"this outgoing label formatting modifier");
            }
            let marker = ByteString::from_bytes(b"__cppgm_label")?;
            vector::push(
                labels,
                LabelUse {
                    first: source.len() as u32,
                    count: marker.len() as u32,
                    operand: piece.operand,
                },
            )?;
            source.append(marker.as_bytes())?;
            continue;
        }
        if plan.base_.locations[operand] == AL_SYMBOL {
            if !matches!(
                piece.format,
                Format::Default | Format::Bare | Format::Address
            ) {
                return unsupported(b"this symbol formatting modifier");
            }
            expand_symbol(
                source,
                symbols,
                plan.base_.symbols[operand],
                definition.dialect,
                piece.format == Format::Default,
                piece.format == Format::Address,
                address_bits,
            )?;
            continue;
        }
        if plan.base_.locations[operand] == AL_IMMEDIATE {
            let mut bits = plan.base_.constants[operand];
            if piece.format == Format::Negated {
                bits.low = bits.low.wrapping_neg();
                bits.high = (!bits.high).wrapping_add(u64::from(bits.low == 0));
            }
            if bits.high != 0 && (bits.high != u64::MAX || bits.low as i64 >= 0) {
                return unsupported(b"immediates exceeding 64 bits");
            }
            if piece.format != Format::Default
                && piece.format != Format::Bare
                && piece.format != Format::Negated
                && piece.format != Format::Address
            {
                return unsupported(b"this immediate formatting modifier");
            }
            if definition.dialect == Dialect::Att && piece.format == Format::Default {
                source.push_back(b'$')?;
            }
            let bracket = piece.format == Format::Address && definition.dialect == Dialect::Intel;
            if bracket {
                source.push_back(b'[')?;
            }
            let spelling = if bits.high != 0 {
                decimal::signed(bits.low as i64)?
            } else {
                decimal::unsigned(bits.low)?
            };
            source.append(spelling.as_bytes())?;
            if bracket {
                source.push_back(b']')?;
            }
            continue;
        }
        let r = plan.base_.registers[operand];
        if plan.base_.locations[operand] == AL_MEMORY {
            if piece.format != Format::Default {
                return unsupported(b"this memory formatting modifier");
            }
            if r == kNoReg {
                expand_symbol(
                    source,
                    symbols,
                    plan.base_.symbols[operand],
                    definition.dialect,
                    false,
                    true,
                    address_bits,
                )?;
            } else {
                let address = Register {
                    bank: RegisterBank::Gpr,
                    number: r,
                    bits: address_bits as u16,
                    offset: 0,
                };
                let name = register_name(&address)?;
                let att = definition.dialect == Dialect::Att;
                let mut place =
                    ByteString::concat(if att { b"(%" } else { b"[" }, name.as_bytes())?;
                place.push_back(if att { b')' } else { b']' })?;
                source.append(place.as_bytes())?;
            }
            continue;
        }
        if piece.format == Format::Address {
            if !is_gpr(r) {
                return unsupported(b"noninteger register address");
            }
            let name = register_name(&Register {
                bank: RegisterBank::Gpr,
                number: r,
                bits: address_bits as u16,
                offset: 0,
            })?;
            let att = definition.dialect == Dialect::Att;
            let mut place = ByteString::concat(if att { b"(%" } else { b"[" }, name.as_bytes())?;
            place.push_back(if att { b')' } else { b']' })?;
            source.append(place.as_bytes())?;
            continue;
        }
        let bank = if r < 16 {
            RegisterBank::Gpr
        } else if r < 48 {
            RegisterBank::Vector
        } else {
            RegisterBank::Mask
        };
        let ty = module.operands[(definition.first_operand + piece.operand) as usize].r#type;
        let mut reg = Register {
            bank,
            number: if r < 16 {
                r
            } else if r < 48 {
                r - 16
            } else {
                r - 48
            },
            bits: if assembly_vector_register(r) && !wide_assembly_operand(ty) {
                128
            } else {
                width(ty) as u16
            },
            offset: 0,
        };
        if piece.bits != 0 {
            reg.bits = piece.bits;
        }
        reg.offset = piece.offset;
        if piece.format != Format::Default && piece.format != Format::Bare {
            return unsupported(b"this register formatting modifier");
        }
        let name = register_name(&reg)?;
        if name.is_empty() {
            return Err(BackendError::from_cstr(
                c"assembly modifier requests an invalid register view",
            )?
            .into());
        }
        if definition.dialect == Dialect::Att && piece.format != Format::Bare {
            source.push_back(b'%')?;
        }
        source.append(name.as_bytes())?;
    }
    Ok(())
}

pub fn prepare_assembly_source(
    module: &AssemblyModule,
    id: u32,
    body: &FunctionBody,
    arguments: &[Value],
    source: &mut ByteString,
    (symbols, labels): (&mut Vec<SymbolUse>, &mut Vec<LabelUse>),
    kernel_memory: Option<&Program>,
) -> Result<Shared<AssemblyPlan>, Error> {
    let definition = &module.templates[id as usize];
    let mut owner = Shared::try_new_with(|| Ok::<_, Error>(AssemblyPlan::default()))?;
    let plan = owner.get_mut().unwrap();
    plan.definition = id;
    for i in 0..definition.base_.operand_count {
        if module.operands[(definition.base_.first_operand + i) as usize]
            .base_
            .flags
            & AO_EXIT_TAG
            != 0
        {
            plan.exit_operand = i;
        }
    }
    for i in 0..definition.base_.operand_count {
        let operand = &module.operands[(definition.base_.first_operand + i) as usize];
        if operand.base_.flags & AO_FLAG != 0 && operand.r#type.kind() == TypeKind::I128 {
            return unsupported(b"128-bit flag outputs");
        }
    }
    let mut clobbers = 0;
    for i in 0..definition.base_.clobber_count {
        let view = &module.clobbers[(definition.base_.first_clobber + i) as usize];
        // The packet retains these writes. Neither register file participates in MIR allocation.
        if matches!(view.bank, RegisterBank::X87 | RegisterBank::Mmx)
            || (view.bank == RegisterBank::Tile && body.pointer_bytes == 8)
        {
            continue;
        }
        let reg = physical(view)?;
        if reg == RSP || reg == RBP {
            return unsupported(b"stack or frame register clobbers");
        }
        clobbers |= assembly_register_bit(reg);
    }
    plan.base_ =
        assign_assembly_operands(module, definition, clobbers, body, arguments, kernel_memory)?;
    plan.writes = clobbers as u32;
    for i in 0..definition.base_.operand_count as usize {
        let operand = &module.operands[definition.base_.first_operand as usize + i];
        if plan.base_.registers[i] == kNoReg {
            continue;
        }
        let bit = ordinary_assembly_mask(plan.base_.registers[i])
            | ordinary_assembly_mask(plan.base_.second(i as u32));
        plan.writes |= bit;
        if operand.base_.flags & AO_READ != 0 || plan.base_.locations[i] == AL_MEMORY {
            plan.reads |= bit;
        }
    }
    expand(
        source,
        module,
        definition,
        plan,
        symbols,
        labels,
        8 * u32::from(body.pointer_bytes),
    )?;
    Ok(owner)
}

pub fn bind_assembly(
    program: &Program,
    (module, id): (&AssemblyModule, u32),
    body: &FunctionBody,
    arguments: &[Value],
    environment: &mut AssemblyEnvironment,
    target: Target,
    (kernel_memory, code16gcc): (Option<&Program>, bool),
) -> Result<Shared<AssemblyPlan>, Error> {
    let mut source = ByteString::new();
    let mut symbols = Vec::new();
    let mut labels = Vec::new();
    let mut owner = prepare_assembly_source(
        module,
        id,
        body,
        arguments,
        &mut source,
        (&mut symbols, &mut labels),
        kernel_memory,
    )?;
    let plan = owner.get_mut().unwrap();
    let definition = &module.templates[id as usize];
    plan.may_unwind = definition.base_.properties & AP_UNWIND != 0;
    if plan.may_unwind && target != Target::Linux {
        return unsupported(b"unwinding x86 inline assembly requires Linux x86-64");
    }
    let parsed = (|| -> Result<(), EnvironmentError> {
        let mut expander = environment.snapshot(program, definition.base_.environment)?;
        let input = module_lines(&source, &symbols, &labels, Dialect::Att)?;
        let mut lines = expander.expand(&input, None)?;
        drop(input);
        if inline_has_sections(&lines)? {
            if plan.may_unwind {
                return unsupported(b"unwinding assembly with separate sections")
                    .map_err(Into::into);
            }
            if target != Target::Linux && !is_i386(target) {
                return unsupported(b"inline assembly sections require ELF").map_err(Into::into);
            }
            plan.module = Some(build_inline_module(
                &mut lines,
                definition.base_.dialect,
                target,
                code16gcc,
                None,
                None,
            )?);
        } else {
            let mut expanded = ModuleLine::default();
            for line in &lines {
                append_module_line(&mut expanded, line)?;
                expanded.text.push_back(b'\n').map_err(ModuleError::from)?;
            }
            let mut syntax = Syntax {
                dialect: definition.base_.dialect,
                register_prefix: definition.base_.dialect == Dialect::Att,
                power_alignment: target == Target::MacOS,
                named_externals: target == Target::Linux || is_i386(target),
                code_bits: if is_i386(target) {
                    if code16gcc { 16 } else { 32 }
                } else {
                    64
                },
                code16gcc,
                ..Syntax::default()
            };
            plan.instructions = parse(
                &expanded.text,
                definition.base_.dialect,
                &expanded.symbols,
                &expanded.labels,
                None,
                Some(&mut syntax),
            )?;
            if plan.may_unwind {
                plan_unwinding_calls(plan, definition)?;
            }
            if !plan.unwind_calls.is_empty() {
                plan.writes |= kCallerSavedGprs | kAllXmms;
            }
            if syntax.named_externals && inline_has_symbol_names(&plan.instructions) {
                let positions = if plan.unwind_calls.is_empty() {
                    None
                } else {
                    Some(&mut plan.module_instruction_positions)
                };
                plan.module = Some(build_inline_module_instructions(
                    &mut plan.instructions,
                    target,
                    positions,
                )?);
            }
        }
        Ok(())
    })();
    match parsed {
        Ok(()) => {}
        Err(EnvironmentError::Native(error)) => return Err(error),
        Err(EnvironmentError::Module(module)) => match module.into_kind() {
            ModuleErrorKind::Allocation(error) => return Err(error.into()),
            ModuleErrorKind::String(error) => return Err(error.into()),
            ModuleErrorKind::Native(error) => return Err(error),
            ModuleErrorKind::Assembly(error) => {
                let digits = decimal::unsigned(u64::from(error.line))?;
                let mut message = ByteString::concat(b"assembly line ", digits.as_bytes())?;
                message.append(b": ")?;
                message.append(error.message.as_bytes())?;
                return Err(BackendError::from_string(message.as_bytes())?.into());
            }
        },
    }
    let targets = append_assembly_exits(plan, definition)?;
    if let Some(module) = &plan.module {
        for exit in &module.exits {
            let operand = exit.operand as usize;
            if operand >= targets.len() || targets[operand] == kNoId {
                return Err(
                    BackendError::from_cstr(c"invalid outgoing assembly label reference")?.into(),
                );
            }
            vector::push(&mut plan.module_exit_targets, targets[operand])?;
        }
    }
    Ok(owner)
}
