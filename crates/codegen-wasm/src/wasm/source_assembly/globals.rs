//! Translation of dev/src/wasm/source_assembly.cpp.
use super::{
    asm_model_h::{Dialect, Format, PieceKind},
    assembly_module_text_h::{
        ModuleCursor, ModuleError, ModuleErrorKind, ModuleLine, module_lines,
    },
    assembly_parser_h::LabelUse,
    ir_symbol_model_h::{SBM_WEAK, SF_REPLACEABLE},
    lowir_assembly_h::{AssemblyModule, AssemblyTemplate},
    lowir_program_h::{ObjectAlias, Program, SymbolKind},
    lowir_types_h::Type,
    wasm_mir_h::{
        Error, Immediate, Op, ValueType, WasmError, effects, immediate_form, read_operation,
        spelling_value_type, value_type,
    },
    wasm_source_assembly_h::{AssemblyGlobalType, InlineStatement, InlineTemplate, SourceAssembly},
};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    ordered_map::OrderedMap,
    vector,
};
use std::ffi::CStr;

type GlobalNames = OrderedMap<ByteString, u32>;

fn global_value_type(text: &ByteString) -> Result<ValueType, Error> {
    for ty in [
        ValueType::I32,
        ValueType::I64,
        ValueType::F32,
        ValueType::F64,
    ] {
        if text.as_bytes() == spelling_value_type(ty) {
            return Ok(ty);
        }
    }
    let message = ByteString::concat(b"unsupported Wasm global type: ", text.as_bytes())?;
    Err(WasmError::new(&message)?.into())
}

fn comma(cursor: &mut ModuleCursor<'_>) -> Result<(), SourceError> {
    if !cursor.take(b',') {
        return Err(cursor.fail_literal(b"expected ',' in Wasm assembly").into());
    }
    Ok(())
}

fn global_declaration(
    cursor: &mut ModuleCursor<'_>,
    pointer: Type,
    output: &mut SourceAssembly,
    names: &mut GlobalNames,
) -> Result<(), SourceError> {
    let name = cursor.word()?;
    comma(cursor)?;
    let ty = global_value_type(&cursor.word()?)?;
    let mut mutable_value = true;
    if cursor.take(b',') {
        if cursor.word()?.as_bytes() != b"immutable" {
            return Err(cursor
                .fail_literal(b"expected immutable Wasm global")
                .into());
        }
        mutable_value = false;
    }
    cursor.finish()?;
    if name.as_bytes() == b"__stack_pointer" {
        if ty != value_type(pointer)? || !mutable_value {
            return Err(
                Error::from(WasmError::from_literal(b"invalid Wasm stack pointer type")?).into(),
            );
        }
        return Ok(());
    }
    let (index, inserted) = names.emplace_copy_entry(name.as_bytes(), || {
        Ok::<_, SourceError>((
            ByteString::from_bytes(name.as_bytes())?,
            (output.globals.len() as u32).wrapping_add(1),
        ))
    })?;
    if inserted {
        let global = AssemblyGlobalType {
            name: ByteString::from_bytes(name.as_bytes())?,
            r#type: ty,
            mutable_value,
        };
        vector::push(&mut output.globals, global)?;
    } else {
        let previous = &output.globals[(*index - 1) as usize];
        if ty != previous.r#type || mutable_value != previous.mutable_value {
            let message =
                ByteString::concat(b"conflicting Wasm assembly global types: ", name.as_bytes())?;
            return Err(Error::from(WasmError::new(&message)?).into());
        }
    }
    Ok(())
}

fn template_lines(
    assembly: &AssemblyModule,
    definition: &AssemblyTemplate,
) -> Result<Vec<ModuleLine>, SourceError> {
    let definition = &definition.base_;
    let mut text = ByteString::new();
    let mut operands = Vec::new();
    for i in 0..definition.piece_count {
        let piece = &assembly.pieces[(definition.first_piece + i) as usize];
        if piece.kind == PieceKind::Text {
            let first = piece.first as usize;
            text.append(&assembly.text.as_bytes()[first..first + piece.count as usize])?;
        } else if piece.kind == PieceKind::Operand
            && (piece.format == Format::Default || piece.format == Format::Bare)
        {
            vector::push(
                &mut operands,
                LabelUse {
                    first: text.len() as u32,
                    count: 1,
                    operand: piece.operand,
                },
            )?;
            text.push_back(1)?;
        } else {
            return Err(Error::from(WasmError::from_literal(
                b"unsupported Wasm assembly template substitution",
            )?)
            .into());
        }
    }
    Ok(module_lines(&text, &[], &operands, Dialect::Att)?)
}

fn module_declarations(
    program: &mut Program,
    output: &mut SourceAssembly,
    names: &mut GlobalNames,
) -> Result<(), SourceError> {
    let assembly = program.assembly.get().unwrap();
    let mut weak = OrderedMap::<ByteString, ()>::new();
    let mut aliases = OrderedMap::<ByteString, ByteString>::new();
    for global in &assembly.globals {
        if !global.arguments.is_empty() {
            return Err(Error::from(WasmError::from_literal(
                b"Wasm module assembly requires literal text",
            )?)
            .into());
        }
        for line in &template_lines(assembly, &assembly.templates[global.definition as usize])? {
            let mut cursor = ModuleCursor::new(line);
            let directive = cursor.word()?;
            match directive.as_bytes() {
                b".globaltype" => {
                    global_declaration(&mut cursor, program.pointer_type(), output, names)?
                }
                b".weak" => {
                    weak.insert_unique_owned(cursor.word()?, ())?;
                }
                b".type" => {
                    cursor.word()?;
                    comma(&mut cursor)?;
                    if !cursor.take(b'@') || cursor.word()?.as_bytes() != b"function" {
                        return Err(cursor
                            .fail_literal(b"Wasm module assembly supports only function aliases")
                            .into());
                    }
                }
                b".set" => {
                    let name = cursor.word()?;
                    comma(&mut cursor)?;
                    let target = cursor.word()?;
                    let (previous, inserted) =
                        aliases.emplace_copy_entry(name.as_bytes(), || {
                            Ok::<_, SourceError>((
                                ByteString::from_bytes(name.as_bytes())?,
                                ByteString::from_bytes(target.as_bytes())?,
                            ))
                        })?;
                    if !inserted && *previous != target {
                        return Err(cursor
                            .fail_literal(b"conflicting Wasm assembly alias")
                            .into());
                    }
                }
                _ => {
                    let message = ByteString::concat(
                        b"unsupported Wasm module assembly directive: ",
                        directive.as_bytes(),
                    )?;
                    return Err(cursor.fail(&message).into());
                }
            }
            cursor.finish()?;
        }
    }
    if aliases.is_empty() && weak.is_empty() {
        return Ok(());
    }
    let mut objects = OrderedMap::<ByteString, u32>::new();
    let (order, names, symbols) = program.ordered_symbols_mut();
    for &id in order {
        let symbol = &symbols[id as usize];
        // The name table and the symbol records are separate fields.
        let name = names
            .spelling_cstr(if symbol.metadata.object != 0 {
                symbol.metadata.object
            } else {
                symbol.name
            })
            .to_bytes();
        let symbol = &mut symbols[id as usize];
        if weak.find_ref(&ByteString::from_bytes(name)?).is_some() {
            symbol.metadata.facts.binding = SBM_WEAK;
            symbol.metadata.facts.flags |= SF_REPLACEABLE.0;
        }
        if symbol.kind == SymbolKind::FunctionDefinition {
            objects.emplace_copy(name, || {
                Ok::<_, SourceError>((ByteString::from_bytes(name)?, id))
            })?;
        }
    }
    aliases.try_for_each_entry(|alias, target| -> Result<(), SourceError> {
        let destination = objects.find_ref_by(|key| key.as_bytes().cmp(target.as_bytes()));
        if weak.find_cursor(alias.as_bytes()).is_end() || destination.is_none() {
            let message = ByteString::concat(
                b"Wasm assembly requires a weak alias of a defined function: ",
                alias.as_bytes(),
            )?;
            return Err(Error::from(WasmError::new(&message)?).into());
        }
        let name = program.intern_name(alias.as_bytes())?;
        let target = *destination.unwrap();
        let signature =
            program.functions[program.symbols[target as usize].detail as usize].signature;
        let id = program.symbol_for(name)?;
        let kind = program.symbols[id as usize].kind;
        if kind == SymbolKind::Unresolved {
            program.declare_function(id, SymbolKind::FunctionDeclaration, signature)?;
        } else if kind != SymbolKind::FunctionDeclaration {
            let message = ByteString::concat(
                b"Wasm assembly alias has a separate definition: ",
                alias.as_bytes(),
            )?;
            return Err(Error::from(WasmError::new(&message)?).into());
        }
        let symbol = &mut program.symbols[id as usize];
        symbol.metadata.facts.binding = SBM_WEAK;
        symbol.metadata.facts.flags |= SF_REPLACEABLE.0;
        vector::push(
            &mut program.aliases,
            ObjectAlias {
                object: name,
                target,
            },
        )?;
        Ok(())
    })
}

fn inline_template(
    assembly: &AssemblyModule,
    definition: &AssemblyTemplate,
    names: &GlobalNames,
    assembly_text: bool,
) -> Result<InlineTemplate, SourceError> {
    let mut result = InlineTemplate::default();
    for line in &template_lines(assembly, definition)? {
        let mut cursor = ModuleCursor::new(line);
        let name = cursor.word()?;
        if name.as_bytes() == b".ascii" && assembly_text {
            let value = cursor.quoted()?;
            cursor.finish()?;
            if !result.directive.is_empty()
                || !result.statements.is_empty()
                || line.labels.len() > 1
                || !value.as_bytes().starts_with(b"->")
            {
                return Err(Error::from(WasmError::from_literal(
                    b"unsupported Wasm inline assembly .ascii sequence",
                )?)
                .into());
            }
            result.directive = ByteString::from_bytes(value.as_bytes())?;
            if let Some(label) = line.labels.first() {
                result.immediate_operand = label.operand;
            }
            continue;
        }
        let mut op = Op::Unreachable;
        if !read_operation(name.as_bytes(), &mut op) || !result.directive.is_empty() {
            let message = ByteString::concat(
                b"unsupported Wasm inline assembly instruction: ",
                name.as_bytes(),
            )?;
            return Err(Error::from(WasmError::new(&message)?).into());
        }
        let mut instruction = InlineStatement { op, index: 0 };
        if op == Op::GlobalGet || op == Op::GlobalSet {
            let symbol = cursor.word()?;
            let Some(&index) = names.find_ref_by(|key| key.as_bytes().cmp(symbol.as_bytes()))
            else {
                let message = ByteString::concat(
                    b"Wasm inline assembly global requires .globaltype: ",
                    symbol.as_bytes(),
                )?;
                return Err(Error::from(WasmError::new(&message)?).into());
            };
            instruction.index = index;
        } else if op == Op::LocalGet || op == Op::LocalSet || op == Op::LocalTee {
            if !cursor.take(1) || line.labels.len() != 1 {
                return Err(Error::from(WasmError::from_literal(
                    b"Wasm inline assembly local requires a GNU operand",
                )?)
                .into());
            }
            instruction.index = line.labels[0].operand;
        } else if immediate_form(op) != Immediate::None || effects(op) != 0 {
            let message = ByteString::concat(
                b"unsupported Wasm inline assembly operand form: ",
                name.as_bytes(),
            )?;
            return Err(Error::from(WasmError::new(&message)?).into());
        }
        cursor.finish()?;
        vector::push(&mut result.statements, instruction)?;
    }
    Ok(result)
}

pub fn prepare_source_assembly(
    program: &mut Program,
    output: &mut SourceAssembly,
    assembly_text: bool,
) -> Result<(), Error> {
    let result = (|| -> Result<(), SourceError> {
        if !program.assembly.get().unwrap().functions.is_empty() {
            return Err(Error::from(WasmError::from_literal(
                b"naked assembly functions are outside the Wasm source profile",
            )?)
            .into());
        }
        let mut names = GlobalNames::new();
        let stack = ByteString::from_bytes(b"__stack_pointer")?;
        names.emplace_copy(stack.as_bytes(), || {
            Ok::<_, SourceError>((ByteString::from_bytes(stack.as_bytes())?, 0))
        })?;
        drop(stack);
        module_declarations(program, output, &mut names)?;
        let assembly = program.assembly.get().unwrap();
        vector::resize_default(&mut output.templates, assembly.templates.len())?;
        let mut global = crate::compat::bit_vector::BitVector::new();
        global.resize(assembly.templates.len(), false)?;
        for declaration in &assembly.globals {
            global.set(declaration.definition as usize, true);
        }
        for (i, definition) in assembly.templates.iter().enumerate() {
            if !global.get(i) {
                output.templates[i] = inline_template(assembly, definition, &names, assembly_text)?;
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => Ok(()),
        Err(SourceError::Wasm(error)) => Err(error),
        Err(SourceError::Module(module)) => match module.into_kind() {
            ModuleErrorKind::Assembly(failure) => Err(WasmError::new(&failure.message)?.into()),
            ModuleErrorKind::Allocation(failure) => Err(failure.into()),
            ModuleErrorKind::String(failure) => Err(failure.into()),
            ModuleErrorKind::Native(_) => {
                unreachable!("module line scanner uses no native operations")
            }
        },
    }
}

enum SourceError {
    Wasm(Error),
    Module(ModuleError),
}

impl From<Error> for SourceError {
    fn from(error: Error) -> Self {
        Self::Wasm(error)
    }
}

impl From<ModuleError> for SourceError {
    fn from(error: ModuleError) -> Self {
        Self::Module(error)
    }
}

impl From<BadAlloc> for SourceError {
    fn from(error: BadAlloc) -> Self {
        Error::from(error).into()
    }
}

impl From<StringError> for SourceError {
    fn from(error: StringError) -> Self {
        Error::from(error).into()
    }
}
