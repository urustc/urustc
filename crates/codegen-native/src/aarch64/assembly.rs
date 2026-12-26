use super::aarch64_error_h::AArch64Error;
use super::aarch64_link_h::{Call26, CondBranch19, Jump26, TestBranch14};
use super::aarch64_mir_h::{AssemblyPacket, Fixup, FrameRule, Op};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::asm_model_h::*;
use super::assembly_module_text_h::{ModuleErrorKind, append_symbol_use, module_lines};
use super::assembly_parser_h::SymbolUse;
use super::elf_format_h::get_le;
use super::lowir_assembly_h::{AssemblyGlobal, AssemblyModule, AssemblyTemplate};
use super::lowir_instruction_h::{Instruction, SymbolId, Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{Opcode, Type, storage_bytes};
use super::native_asm_constraints_h::{
    AssemblyBinding, assign_assembly_operands, kAArch64BindingRegisters,
};
use super::native_asm_environment_h::{AssemblyEnvironment, EnvironmentError};
use super::native_asm_inline_module_h::{InlineAssemblyModule, build_inline_module};
use super::object_file_h::{AssemblyFragment, ObjectFile, SectionKind};
use super::target_model_h::Target;
use crate::compat::{
    byte_string::{ByteString, StringError},
    decimal,
    exception::RuntimeError,
    shared::InplaceShared,
    vector,
};
use std::io::{Cursor, Write};

const kAssemblyAddress: u32 = 9;
const kVectorBase: u32 = 32;
// What the selector needs to compute addresses and constants: x9-x11, x15-x17
// and v16-v17. An operand in one of these is in another register meanwhile.
const kScratch: u64 = 0x0003_0000_0003_8e00;

// std::vector::at and the substring append have a checked, formatted
// std::logic_error path. Use the existing logic-error transport for both.
fn range_error(arguments: std::fmt::Arguments<'_>) -> Error {
    let mut buffer = [0; 192];
    let mut message = Cursor::new(buffer.as_mut_slice());
    message.write_fmt(arguments).unwrap();
    let length = message.position() as usize;
    match RuntimeError::new(&buffer[..length]) {
        Ok(message) => StringError::Length(message).into(),
        Err(error) => error.into(),
    }
}

pub(super) fn checked_entry<T>(entries: &[T], index: u32) -> Result<&T, Error> {
    entries.get(index as usize).ok_or_else(|| {
        range_error(format_args!(
            "vector::_M_range_check: __n (which is {index}) >= this->size() (which is {})",
            entries.len()
        ))
    })
}

fn clobber_mask(module: &AssemblyModule, definition: &AssemblyTemplate) -> Result<u64, Error> {
    let mut mask = 0;
    for i in 0..definition.base_.clobber_count {
        let reg = &module.clobbers[definition.base_.first_clobber.wrapping_add(i) as usize];
        if reg.bank != RegisterBank::Gpr && reg.bank != RegisterBank::Vector {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 assembly clobber bank",
            )?)?
            .into());
        }
        mask |= register_bit(reg.bank, reg.number);
    }
    Ok(mask)
}

fn register_bit(bank: RegisterBank, number: u8) -> u64 {
    let base = if bank == RegisterBank::Vector {
        kVectorBase
    } else {
        0
    };
    1u64 << (base + u32::from(number))
}

/// Where operands in [`kScratch`] registers are while others are staged or
/// stored.
struct Held {
    free: u64,
    moves: Vec<(u32, u32)>,
}

impl Held {
    /// `taken` has the registers of all operands of this direction.
    fn new(taken: u64) -> Self {
        Self {
            free: kAArch64BindingRegisters & !kScratch & !(1 << 30) & !taken,
            moves: Vec::new(),
        }
    }

    /// The register to use for `reg` meanwhile.
    fn place(&mut self, reg: u32) -> Result<u32, Error> {
        if kScratch & (1u64 << reg) == 0 {
            return Ok(reg);
        }
        if let Some(&(_, other)) = self.moves.iter().find(|&&(of, _)| of == reg) {
            return Ok(other);
        }
        let bank = if reg < kVectorBase {
            u64::from(u32::MAX)
        } else {
            u64::from(u32::MAX) << kVectorBase
        };
        let free = self.free & bank;
        if free == 0 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"AArch64 assembly operands leave no register to load them with",
            )?)?
            .into());
        }
        let other = free.trailing_zeros();
        self.free &= !(1u64 << other);
        vector::push(&mut self.moves, (reg, other))?;
        Ok(other)
    }
}

fn register_operand(reg: u32, bits: u16) -> Result<ByteString, StringError> {
    if reg < kVectorBase {
        let digits = decimal::unsigned(u64::from(reg))?;
        let mut prefix = ByteString::from_bytes(if bits == 32 { b"w" } else { b"x" })?;
        prefix.append(digits.as_bytes())?;
        return Ok(prefix);
    }
    let kind = match bits {
        8 => b'b',
        16 => b'h',
        32 => b's',
        64 => b'd',
        128 => b'q',
        _ => b'v',
    };
    let digits = decimal::unsigned(u64::from(reg - kVectorBase))?;
    let mut prefix = ByteString::from_count(1, kind)?;
    prefix.append(digits.as_bytes())?;
    Ok(prefix)
}

/// The load or store of a vector register's lowest `bytes`.
fn vector_access(store: bool, bytes: u64) -> Op {
    let (load_op, store_op) = match bytes {
        1 => (Op::LdrByte, Op::StrByte),
        2 => (Op::LdrHalf, Op::StrHalf),
        4 => (Op::LdrS, Op::StrS),
        8 => (Op::LdrD, Op::StrD),
        _ => (Op::LdrQ, Op::StrQ),
    };
    if store { store_op } else { load_op }
}

fn symbol_operand(
    program: &Program,
    reference: &SymbolReference,
) -> Result<ByteString, StringError> {
    let symbol = &program.symbols[reference.symbol as usize];
    let name = if symbol.metadata.object != 0 {
        symbol.metadata.object
    } else {
        symbol.name
    };
    let spelling = program.spelling_cstr(name);
    let mut result = ByteString::from_bytes(spelling.to_bytes())?;
    if reference.addend != 0 {
        if reference.addend > 0 {
            result.push_back(b'+')?;
        }
        result.append(decimal::signed(reference.addend)?.as_bytes())?;
    }
    Ok(result)
}

fn expand(
    source: &mut ByteString,
    program: &Program,
    definition: &AssemblyTemplate,
    binding: &AssemblyBinding,
    unique: u64,
    mut symbols: Option<&mut Vec<SymbolId>>,
    mut uses: Option<&mut Vec<SymbolUse>>,
) -> Result<(), Error> {
    let module = program.assembly.get().unwrap();
    for i in 0..definition.base_.piece_count {
        let piece = &module.pieces[definition.base_.first_piece.wrapping_add(i) as usize];
        if piece.kind == PieceKind::Text {
            let first = piece.first as usize;
            let bytes = module.text.as_bytes().get(first..).ok_or_else(|| {
                range_error(format_args!(
                    "basic_string::append: __pos (which is {first}) > this->size() (which is {})",
                    module.text.len()
                ))
            })?;
            source.append(&bytes[..bytes.len().min(piece.count as usize)])?;
            continue;
        }
        if piece.kind == PieceKind::Unique {
            source.append(decimal::unsigned(unique)?.as_bytes())?;
            continue;
        }
        if piece.kind != PieceKind::Operand {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 source assembly piece",
            )?)?
            .into());
        }
        let operand = piece.operand as usize;
        let location = binding.locations[operand];
        let reg = binding.registers[operand];
        let value = binding.constants[operand].low;
        match location {
            AL_REGISTER if piece.format != Format::Address => {
                source.append(register_operand(u32::from(reg), piece.bits)?.as_bytes())?;
            }
            AL_REGISTER | AL_MEMORY => {
                let mut text = register_operand(u32::from(reg), 64)?;
                text.insert_prefix(b"[")?;
                text.push_back(b']')?;
                source.append(text.as_bytes())?;
            }
            AL_LABEL => {
                // The pinned host constructs the right-hand decimal before
                // the left concatenation. The two-rvalue overload may adopt it.
                let mut tag = decimal::unsigned(value)?;
                let mut label = decimal::unsigned(unique)?;
                label.insert_prefix(b".Lcppgm.asm.")?;
                label.push_back(b'.')?;
                let length = label.len() + tag.len();
                if length > label.capacity() && length <= tag.capacity() {
                    tag.insert_prefix(label.as_bytes())?;
                    source.append(tag.as_bytes())?;
                } else {
                    label.append(tag.as_bytes())?;
                    source.append(label.as_bytes())?;
                }
            }
            AL_SYMBOL => {
                let reference = &binding.symbols[operand];
                if let Some(uses) = uses.as_deref_mut() {
                    append_symbol_use(source, uses, *reference)?;
                } else {
                    source.append(symbol_operand(program, reference)?.as_bytes())?;
                    vector::push(symbols.as_deref_mut().unwrap(), reference.symbol)?;
                }
            }
            AL_IMMEDIATE => {
                if value == 0 && (piece.bits == 32 || piece.bits == 64) {
                    source.append(if piece.bits == 32 { b"wzr" } else { b"xzr" })?;
                } else {
                    let number = if piece.format == Format::Negated {
                        value.wrapping_neg()
                    } else {
                        value
                    };
                    source.append(decimal::signed(number as i64)?.as_bytes())?;
                }
            }
            _ => {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unsupported AArch64 source assembly operand",
                )?)?
                .into());
            }
        }
    }
    Ok(())
}

/// The register for the number of the label that the statement left by: one
/// that no operand has.
fn assembly_tag(binding: &AssemblyBinding) -> u32 {
    let free = |reg: &u32| {
        !binding
            .registers
            .iter()
            .any(|&bound| u32::from(bound) == *reg)
    };
    [17, 16, 15, 11, 10, 9].into_iter().find(free).unwrap_or(17)
}

fn append_assembly_labels(
    source: &mut ByteString,
    binding: &AssemblyBinding,
    unique: u64,
) -> Result<(), StringError> {
    let mut prefix = decimal::unsigned(unique)?;
    prefix.insert_prefix(b".Lcppgm.asm.")?;
    prefix.push_back(b'.')?;
    if !binding.locations.contains(&AL_LABEL) {
        return Ok(());
    }
    let tag_register = register_operand(assembly_tag(binding), 32)?;
    {
        let mut next = ByteString::concat(b"\n\tmov ", tag_register.as_bytes())?;
        next.append(b", #0\n\tb ")?;
        next.append(prefix.as_bytes())?;
        next.append(b"join\n")?;
        source.append(next.as_bytes())?;
    }
    for i in 0..binding.locations.len() {
        if binding.locations[i] == AL_LABEL {
            let tag = decimal::unsigned(binding.constants[i].low)?;
            let mut next = ByteString::concat(prefix.as_bytes(), tag.as_bytes())?;
            next.append(b":\n\tmov ")?;
            next.append(tag_register.as_bytes())?;
            next.append(b", #")?;
            next.append(tag.as_bytes())?;
            next.append(b"\n\tb ")?;
            next.append(prefix.as_bytes())?;
            next.append(b"join\n")?;
            source.append(next.as_bytes())?;
        }
    }
    source.append(ByteString::concat(prefix.as_bytes(), b"join:\n")?.as_bytes())
}

pub fn prepare_global_assembly(
    program: &Program,
    entry: &AssemblyGlobal,
    unique: u64,
    source: &mut ByteString,
    uses: &mut Vec<SymbolUse>,
) -> Result<(), EnvironmentError> {
    let module = program.assembly.get().unwrap();
    let definition = checked_entry(&module.templates, entry.definition)?;
    let mut constants = FunctionBody::default();
    vector::assign_copy(&mut constants.literals, &entry.literals)?;
    let binding = assign_assembly_operands(
        module,
        definition,
        clobber_mask(module, definition)?,
        &constants,
        &entry.arguments,
        None,
    )?;
    expand(
        source,
        program,
        definition,
        &binding,
        unique,
        None,
        Some(uses),
    )?;
    Ok(())
}

pub fn emit_file_assembly(
    program: &Program,
    symbols: &[u32],
    object: &mut ObjectFile,
) -> Result<(), Error> {
    let Some(module) = program.assembly.get() else {
        return Ok(());
    };
    if module.globals.is_empty() && module.functions.is_empty() {
        return Ok(());
    }
    let code = object.add_section_name(c".text", SectionKind::Text, 4)?;
    for entry in &module.globals {
        let mut constants = FunctionBody::default();
        vector::assign_copy(&mut constants.literals, &entry.literals)?;
        let template = (entry.definition, &constants, entry.arguments.as_slice());
        list_template(program, template, symbols, object, code)?;
    }
    for function in &module.functions {
        let metadata = &program.symbols[function.symbol as usize].metadata;
        let section = if metadata.section != 0 {
            let name = program.spelling_cstr(metadata.section);
            object.add_section_name(name, SectionKind::Text, 4)?
        } else {
            object.add_section_name(c".text", SectionKind::Text, 4)?
        };
        let start = object.sections[section as usize].bytes.len() as u64;
        let body = function.body.get().expect("assembly function has a body");
        for inst in body.instructions.iter().filter(|i| i.op == Opcode::Asm) {
            let first = inst.extra_first as usize;
            let arguments = &body.operands[first..first + inst.extra_count as usize];
            let template = (inst.immediate as u32, body, arguments);
            list_template(program, template, symbols, object, section)?;
        }
        let size = object.sections[section as usize].bytes.len() as u64 - start;
        let symbol = &mut object.symbols[*checked_entry(symbols, function.symbol)? as usize];
        (symbol.section, symbol.value, symbol.size) = (section, start, size);
    }
    Ok(())
}

/// Lists `template`, its constants and its arguments, at the end of
/// `section`, where one word stands for it.
fn list_template(
    program: &Program,
    (template, constants, arguments): (u32, &FunctionBody, &[Value]),
    symbols: &[u32],
    object: &mut ObjectFile,
    code: u32,
) -> Result<(), Error> {
    let module = program.assembly.get().unwrap();
    let definition = checked_entry(&module.templates, template)?;
    let binding = assign_assembly_operands(
        module,
        definition,
        clobber_mask(module, definition)?,
        constants,
        arguments,
        None,
    )?;
    let mut text = ByteString::new();
    let mut referenced = Vec::new();
    expand(
        &mut text,
        program,
        definition,
        &binding,
        object.assembly_fragments.len() as u64,
        Some(&mut referenced),
        None,
    )?;
    for &symbol in &referenced {
        vector::push(
            &mut object.assembly_symbols,
            *checked_entry(symbols, symbol)?,
        )?;
    }
    let section = &mut object.sections[code as usize];
    vector::push(
        &mut object.assembly_fragments,
        AssemblyFragment {
            section: code,
            offset: section.bytes.len() as u64,
            text,
        },
    )?;
    let size = section.bytes.len() + 4;
    vector::resize(&mut section.bytes, size, 0)?;
    section.size = section.bytes.len() as u64;
    Ok(())
}

impl Selector<'_> {
    pub(super) fn assembly_clobbers(
        &self,
        inst: &Instruction,
        include_fixed: bool,
    ) -> Result<u64, Error> {
        let module = self.program_.assembly.get().unwrap();
        let definition = checked_entry(&module.templates, inst.immediate as u32)?;
        let mut mask = clobber_mask(module, definition)?;
        if include_fixed && definition.base_.properties & AP_UNWIND != 0 {
            mask |= (1u64 << 30) | 0x7ffff | (0xffff00ffu64 << 32);
        }
        if include_fixed {
            for i in 0..definition.base_.operand_count {
                let operand =
                    &module.operands[definition.base_.first_operand.wrapping_add(i) as usize].base_;
                for j in 0..u32::from(operand.alternative_count) {
                    let alt =
                        &module.alternatives[operand.first_alternative.wrapping_add(j) as usize];
                    if alt.group_count != 1 {
                        continue;
                    }
                    let group = &module.groups[alt.first_group as usize];
                    let reg = &module.registers[group.first_register as usize];
                    if group.register_count == 1 {
                        mask |= register_bit(reg.bank, reg.number);
                    }
                }
            }
        }
        Ok(mask)
    }

    fn stage_assembly_inputs(
        &mut self,
        inst: &Instruction,
        binding: &AssemblyBinding,
    ) -> Result<(), Error> {
        let module = self.program_.assembly.get().unwrap();
        let definition = checked_entry(&module.templates, inst.immediate as u32)?;
        let input = |i: u32| {
            let source = &module.operands[definition
                .base_
                .first_operand
                .wrapping_add(binding.sources[i as usize])
                as usize];
            let location = binding.locations[i as usize];
            (location == AL_MEMORY || (location == AL_REGISTER && source.base_.input != kNoId))
                .then_some((source, location, u32::from(binding.registers[i as usize])))
        };
        let taken = (0..definition.base_.operand_count)
            .filter_map(input)
            .fold(0, |taken, (_, _, reg)| taken | (1u64 << reg));
        let mut held = Held::new(taken);
        let mut staged = 0u64;
        for i in 0..definition.base_.operand_count {
            let operand = &module.operands[definition.base_.first_operand.wrapping_add(i) as usize];
            let Some((source, location, reg)) = input(i) else {
                continue;
            };
            if staged & (1u64 << reg) != 0 {
                continue;
            }
            staged |= 1u64 << reg;
            let reg = held.place(reg)?;
            let body = self.body_;
            let argument = |i| body.operands[inst.extra_first.wrapping_add(i) as usize];
            if location == AL_MEMORY {
                self.address(
                    reg,
                    argument(if source.base_.input_storage {
                        source.base_.input
                    } else {
                        operand.base_.output
                    }),
                )?;
            } else if source.base_.input_storage {
                self.address(kAssemblyAddress, argument(source.base_.input))?;
                if reg < kVectorBase {
                    self.access(
                        false,
                        reg,
                        kAssemblyAddress,
                        0,
                        storage_bytes(operand.r#type) as u32,
                    )?;
                } else {
                    let bytes = storage_bytes(operand.r#type);
                    self.out_.emit(
                        vector_access(false, bytes),
                        reg - kVectorBase,
                        kAssemblyAddress,
                        0,
                        0,
                    )?;
                }
            } else if reg < kVectorBase {
                self.value(reg, argument(source.base_.input), source.r#type)?;
            } else {
                let value = argument(source.base_.input);
                self.stage_vector_input(reg - kVectorBase, value, source.r#type)?;
            }
        }
        for &(reg, from) in &held.moves {
            self.move_operand(reg, from)?;
        }
        Ok(())
    }

    fn move_operand(&mut self, to: u32, from: u32) -> Result<(), Error> {
        if to < kVectorBase {
            self.r#move(to, from)?;
        } else {
            self.vector_move(to - kVectorBase, from - kVectorBase)?;
        }
        Ok(())
    }

    /// Puts `value` into vector register `reg`, at its lower end.
    fn stage_vector_input(&mut self, reg: u32, value: Value, of: Type) -> Result<(), Error> {
        let bytes = storage_bytes(of);
        let from = if of.is_float() {
            self.fp_operand(value, of, reg)?
        } else if bytes >= 16 {
            self.vector_value(value, reg)?
        } else if of.is_object() {
            self.address(kAssemblyAddress, value)?;
            let load = vector_access(false, bytes);
            return Ok(self.out_.emit(load, reg, kAssemblyAddress, 0, 0)?);
        } else {
            self.value(kAssemblyAddress, value, of)?;
            return Ok(self.out_.emit(Op::FmovDX, reg, kAssemblyAddress, 0, 0)?);
        };
        Ok(self.vector_move(reg, from)?)
    }

    fn store_assembly_outputs(
        &mut self,
        inst: &Instruction,
        binding: &AssemblyBinding,
    ) -> Result<(), Error> {
        let module = self.program_.assembly.get().unwrap();
        let definition = checked_entry(&module.templates, inst.immediate as u32)?;
        let output = |i: u32| {
            let operand = &module.operands[definition.base_.first_operand.wrapping_add(i) as usize];
            let reg = if operand.base_.flags & AO_EXIT_TAG != 0 {
                assembly_tag(binding)
            } else {
                u32::from(binding.registers[i as usize])
            };
            (operand.base_.output != kNoId && binding.locations[i as usize] != AL_MEMORY)
                .then_some((operand, reg))
        };
        let registers = (0..definition.base_.operand_count)
            .filter_map(output)
            .filter(|(operand, _)| operand.base_.flags & AO_FLAG == 0)
            .map(|(_, reg)| reg);
        let mut held = Held::new(
            registers
                .clone()
                .fold(0, |taken, reg| taken | (1u64 << reg)),
        );
        for reg in registers {
            held.place(reg)?;
        }
        for &(reg, to) in &held.moves {
            self.move_operand(to, reg)?;
        }
        for i in 0..definition.base_.operand_count {
            let Some((operand, mut reg)) = output(i) else {
                continue;
            };
            self.address(
                kAssemblyAddress,
                self.body_.operands[inst.extra_first.wrapping_add(operand.base_.output) as usize],
            )?;
            if operand.base_.flags & AO_FLAG == 0 {
                reg = held.place(reg)?;
            } else {
                reg = 16;
                self.out_.emit(
                    Op::CsincW,
                    reg,
                    31,
                    31,
                    u32::from(operand.base_.condition ^ 1) << 12,
                )?;
            }
            let bytes = storage_bytes(operand.r#type);
            if reg < kVectorBase {
                self.access(true, reg, kAssemblyAddress, 0, bytes as u32)?;
            } else {
                let op = vector_access(true, bytes);
                self.out_
                    .emit(op, reg - kVectorBase, kAssemblyAddress, 0, 0)?;
            }
        }
        Ok(())
    }
}

fn assemble_inline(
    program: &Program,
    environment: &mut AssemblyEnvironment,
    prefix: u32,
    source: &ByteString,
    uses: &[SymbolUse],
    target: Target,
    stack_changes: Option<&mut Vec<i32>>,
) -> Result<InplaceShared<InlineAssemblyModule>, Error> {
    let assembled = (|| -> Result<InplaceShared<InlineAssemblyModule>, EnvironmentError> {
        let mut expander = environment.snapshot(program, prefix)?;
        let mut lines = module_lines(source, uses, &[], Dialect::AArch64)?;
        let module = build_inline_module(
            &mut lines,
            Dialect::AArch64,
            target,
            false,
            Some(&mut expander),
            stack_changes,
        )?;
        let text = module.main();
        if text.bytes.len() & 3 != 0 || text.align > 4 {
            return Err(Error::from(AArch64Error::new(&ByteString::from_bytes(
                b"inline AArch64 assembly requires word-sized contributions and alignment at most four",
            ).map_err(Error::from)?)?).into());
        }
        if text.bytes.is_empty()
            && module
                .object
                .symbols
                .iter()
                .any(|symbol| symbol.section == module.text)
        {
            return Err(Error::from(AArch64Error::new(
                &ByteString::from_bytes(b"AArch64 inline label requires a code contribution")
                    .map_err(Error::from)?,
            )?)
            .into());
        }
        Ok(module)
    })();
    match assembled {
        Ok(module) => Ok(module),
        Err(EnvironmentError::Native(error)) => Err(error),
        Err(EnvironmentError::Module(module)) => match module.into_kind() {
            ModuleErrorKind::Native(error) => Err(error),
            ModuleErrorKind::Allocation(error) => Err(error.into()),
            ModuleErrorKind::String(error) => Err(error.into()),
            ModuleErrorKind::Assembly(error) => {
                let mut message = decimal::unsigned(u64::from(error.line))?;
                message.insert_prefix(b"inline assembly line ")?;
                message.append(b": ")?;
                message.append(error.message.as_bytes())?;
                Err(AArch64Error::new(&message)?.into())
            }
        },
    }
}

// Use the assembled words so branches with resolved local labels have their final targets.
fn assembly_stack_depths(
    module: &InlineAssemblyModule,
    changes: &[i32],
    stack_allowed: bool,
    depths: &mut Vec<u32>,
    calls: &mut Vec<u32>,
) -> Result<(), Error> {
    let text = module.main();
    let count = changes.len() as u32;
    if module.object.sections.len() != 2 || text.bytes.len() as u64 != u64::from(count) * 4 {
        return Err(AArch64Error::new(&ByteString::from_bytes(
            b"unwinding assembly requires contiguous instructions in its code section",
        )?)?
        .into());
    }
    let mut external = Vec::new();
    vector::assign(&mut external, count as usize, 0u8)?;
    for relocation in &text.relocations {
        if relocation.r#type == Call26
            && checked_entry(&module.object.symbols, relocation.symbol)?.section == module.text
        {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unwinding assembly call requires a target outside its template",
            )?)?
            .into());
        }
        if matches!(
            relocation.r#type,
            Call26 | Jump26 | CondBranch19 | TestBranch14
        ) {
            let index = relocation.offset / 4;
            let len = external.len();
            *external.get_mut(index as usize).ok_or_else(|| range_error(format_args!(
                "vector::_M_range_check: __n (which is {index}) >= this->size() (which is {len})",
            )))? = 1;
        }
    }
    vector::assign(depths, count as usize + 1, kNoId)?;
    let mut work = Vec::new();
    let enter =
        |depths: &mut [u32], work: &mut Vec<u32>, index: i64, depth: i64| -> Result<(), Error> {
            if index < 0 || index > i64::from(count) {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unwinding assembly branches outside its template",
                )?)?
                .into());
            }
            if !(0..=i64::from(i32::MAX)).contains(&depth)
                || (index == i64::from(count) && depth != 0)
            {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unwinding assembly has an unbalanced stack",
                )?)?
                .into());
            }
            let old = &mut depths[index as usize];
            if *old != kNoId && i64::from(*old) != depth {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unwinding assembly has conflicting stack depths",
                )?)?
                .into());
            }
            if *old == kNoId && index < i64::from(count) {
                vector::push(work, index as u32)?;
            }
            *old = depth as u32;
            Ok(())
        };
    enter(depths, &mut work, 0, 0)?;
    let mut next = 0;
    while next < work.len() {
        let index = work[next] as usize;
        next += 1;
        let depth = depths[index];
        let word = get_le(&text.bytes[4 * index..], 4) as u32;
        let direct_call = word >> 26 == 0x25;
        let indirect_call = word & 0xfffffc1f == Op::Blr.0;
        if direct_call || indirect_call {
            if (direct_call && external[index] == 0) || !stack_allowed || depth & 15 != 0 {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unwinding assembly call requires an ABI call and an aligned stack",
                )?)?
                .into());
            }
            vector::push(calls, index as u32)?;
        } else if word & 0xfe000000 == 0xd6000000 {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unwinding assembly cannot branch indirectly except for calls",
            )?)?
            .into());
        }
        let jump = word >> 26 == 5;
        let test = word & 0x7e000000 == 0x36000000;
        let conditional =
            test || word & 0xff000010 == 0x54000000 || word & 0x7e000000 == 0x34000000;
        if jump || conditional {
            if external[index] != 0 {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unwinding assembly branches outside its template",
                )?)?
                .into());
            }
            let width = if jump {
                26
            } else if test {
                14
            } else {
                19
            };
            let field = (word >> if jump { 0 } else { 5 }) & ((1u32 << width) - 1);
            let displacement = ((field << (32 - width)) as i32) >> (32 - width);
            enter(
                depths,
                &mut work,
                index as i64 + i64::from(displacement),
                i64::from(depth),
            )?;
        }
        if changes[index] == i32::MIN || (changes[index] != 0 && !stack_allowed) {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unwinding assembly has an untracked stack change",
            )?)?
            .into());
        }
        if !jump {
            enter(
                depths,
                &mut work,
                index as i64 + 1,
                i64::from(depth) + i64::from(changes[index]),
            )?;
        }
    }
    calls.sort_unstable();
    Ok(())
}

impl Selector<'_> {
    pub(super) fn inline_assembly(&mut self, inst: &Instruction) -> Result<(), Error> {
        let module = self.program_.assembly.get().unwrap();
        let definition = checked_entry(&module.templates, inst.immediate as u32)?;
        let first = inst.extra_first as usize;
        let mut arguments = Vec::new();
        vector::assign_copy(
            &mut arguments,
            &self.body_.operands[first..first + inst.extra_count as usize],
        )?;
        let binding = assign_assembly_operands(
            module,
            definition,
            self.assembly_clobbers(inst, false)?,
            self.body_,
            &arguments,
            None,
        )?;
        self.stage_assembly_inputs(inst, &binding)?;

        let identity = if self.assembly_.is_some() {
            self.assembly_identity_
        } else {
            self.symbol_
        };
        let unique = (u64::from(identity) << 32) | self.out_.assembly.len() as u64;
        let mut source = ByteString::new();
        let mut uses = Vec::new();
        let (symbols, spans) = if self.assembly_.is_some() {
            (None, Some(&mut uses))
        } else {
            (Some(&mut self.out_.assembly_symbols), None)
        };
        expand(
            &mut source,
            self.program_,
            definition,
            &binding,
            unique,
            symbols,
            spans,
        )?;
        append_assembly_labels(&mut source, &binding, unique)?;
        let index = self.out_.assembly.len() as u32;
        if let Some(assembly) = self.assembly_.as_deref_mut() {
            let may_unwind = definition.base_.properties & AP_UNWIND != 0;
            let mut changes = Vec::new();
            let assembled = assemble_inline(
                self.program_,
                assembly,
                definition.base_.environment,
                &source,
                &uses,
                self.program_.target,
                if may_unwind { Some(&mut changes) } else { None },
            )?;
            let mut depths = Vec::new();
            let mut calls = Vec::new();
            if may_unwind {
                assembly_stack_depths(
                    &assembled,
                    &changes,
                    definition.base_.properties & AP_STACK != 0,
                    &mut depths,
                    &mut calls,
                )?;
            }
            let words = (assembled.main().bytes.len() / 4) as u32;
            if words != 0
                || assembled.object.sections.len() > 2
                || assembled.object.symbols.len() > 1
            {
                let mut depth = 0;
                let mut call = 0;
                for word in 0..words {
                    if may_unwind
                        && depths[word as usize] != kNoId
                        && depths[word as usize] != depth
                    {
                        depth = depths[word as usize];
                        if !self.dynamic_stack_ {
                            self.out_.frame_rule(
                                FrameRule::Offset,
                                31,
                                self.frame_.wrapping_add(depth),
                            )?;
                        }
                    }
                    if call < calls.len() && calls[call] == word {
                        self.assembly_call(inst, depth)?;
                        call += 1;
                    }
                    self.out_.reference(Op::Nop, Fixup::Assembly, index, 0, 0)?;
                    self.out_.code.last_mut().unwrap().addend = word as i32;
                }
                if depth != 0 && !self.dynamic_stack_ {
                    self.out_.frame_rule(FrameRule::Offset, 31, self.frame_)?;
                }
                vector::push(
                    &mut self.out_.assembly,
                    AssemblyPacket {
                        listing: ByteString::new(),
                        module: Some(assembled),
                    },
                )?;
            }
        } else {
            if definition.base_.properties & AP_UNWIND != 0 {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unwinding AArch64 inline assembly requires integrated assembly",
                )?)?
                .into());
            }
            self.out_.reference(Op::Nop, Fixup::Assembly, index, 0, 0)?;
            vector::push(
                &mut self.out_.assembly,
                AssemblyPacket {
                    listing: source,
                    module: None,
                },
            )?;
        }
        self.store_assembly_outputs(inst, &binding)
    }
}
