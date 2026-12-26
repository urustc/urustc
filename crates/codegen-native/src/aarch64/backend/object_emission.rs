use super::aarch64_assembly_cpp::checked_entry;
use super::aarch64_link_h::Abs64;
use super::aarch64_mir_h::{
    Fixup, Function, Op, add_section_symbol, dump_function, emit_file_assembly, emit_unwind,
    encode, external_symbol, kLeafKept, place_short_loops, prepare_global_assembly,
};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::assembly_module_text_h::ModuleErrorKind;
use super::backend_error_h::BackendError;
use super::host_builtins_h::kHostBuiltins;
use super::ir_symbol_model_h::{
    GSM_READONLY, GSM_THREAD_LOCAL, SBM_INTERNAL, SBM_WEAK, SF_KEEP_ALIAS, SF_REPLACEABLE,
    SR_ENTRY, SR_FINI, SR_INIT, SV_DEFAULT, SV_HIDDEN, SV_INTERNAL, SV_PROTECTED,
};
use super::lowir_instruction_h::{SymbolId, kNoId};
use super::lowir_name_table_h::NameId;
use super::lowir_program_h::{
    ObjectAlias, Program, SymbolKind, is_function_kind, order_as_written,
};
use super::lowir_startup_sections_h::{finalizer_section, initializer_section};
use super::lowir_types_h::Opcode;
use super::machine_global_data_h::{
    extend_data, global_has_addresses, global_is_zero, global_size, object_identities, write_global,
};
use super::machine_wide_helpers_h::legalize_wide_helpers;
use super::native_asm_environment_h::{AssemblyEnvironment, EnvironmentError};
use super::native_asm_inline_module_h::InlineModulePlacement;
use super::native_asm_module_cpp::assembly_diagnostic;
use super::native_asm_module_h::emit_assembly_items;
use super::object_file_h as obj;
use super::target_model_h::{Architecture, is_aarch64, is_darwin};
use crate::compat::{
    BadAlloc, byte_string::ByteString, ordered_map::OrderedMap, owned::Owned, vector,
};
use std::ffi::CStr;

type ExplicitSections = OrderedMap<(NameId, u8), u32>;

fn explicit_section(
    program: &Program,
    name: NameId,
    kind: obj::SectionKind,
    align: u32,
    object: &mut obj::ObjectFile,
    sections: &mut ExplicitSections,
) -> Result<u32, BadAlloc> {
    let key = (name, kind as u8);
    let (index, inserted) = sections.emplace_copy_entry(&key, || Ok::<_, BadAlloc>((key, 0)))?;
    if inserted {
        let spelling = program.spelling_cstr(name);
        *index = object.add_section_name(spelling, kind, u64::from(align))?;
    } else {
        let section = &mut object.sections[*index as usize];
        section.align = section.align.max(u64::from(align));
    }
    Ok(*index)
}

fn define_global(
    program: &Program,
    id: SymbolId,
    symbols: &[u32],
    out: &mut obj::ObjectFile,
    host: bool,
    sections: &mut ExplicitSections,
) -> Result<(), Error> {
    let source = &program.symbols[id as usize];
    let global = &program.globals[source.detail as usize];
    let tls = source.metadata.facts.storage == GSM_THREAD_LOCAL;
    let mut align = 0;
    let size = global_size(program, global, &mut align);
    let readonly = source.metadata.facts.storage == GSM_READONLY;
    let explicit_name = if source.metadata.section != 0 {
        Some(program.spelling_cstr(source.metadata.section))
    } else {
        None
    };
    let bss = !readonly
        && explicit_name.is_none_or(|name| name.to_bytes().starts_with(b".bss"))
        && global_is_zero(program, global)?;
    // The loader rebases address initializers before making this data read-only.
    let relro =
        host && readonly && source.metadata.section == 0 && global_has_addresses(program, global);
    let name = if let Some(name) = explicit_name {
        name
    } else if tls {
        if bss { c".tbss" } else { c".tdata" }
    } else if readonly {
        if relro { c".data.rel.ro" } else { c".rodata" }
    } else if bss {
        c".bss"
    } else {
        c".data"
    };
    let symbol = symbols[id as usize] as usize;
    let mut priority = 0;
    let kind = if tls {
        if bss {
            obj::SectionKind::TlsBss
        } else {
            obj::SectionKind::TlsData
        }
    } else if initializer_section(name, &mut priority) {
        obj::SectionKind::InitArray
    } else if finalizer_section(name, &mut priority) {
        obj::SectionKind::FiniArray
    } else if readonly && !relro {
        obj::SectionKind::Rodata
    } else if bss {
        obj::SectionKind::Bss
    } else {
        obj::SectionKind::Data
    };
    out.symbols[symbol].section = if explicit_name.is_none() {
        out.add_section_name(name, kind, u64::from(align))?
    } else {
        explicit_section(program, source.metadata.section, kind, align, out, sections)?
    };
    let symbol = &mut out.symbols[symbol];
    let section = &mut out.sections[symbol.section as usize];
    let mask = u64::from(align.wrapping_sub(1));
    symbol.value = section.size.wrapping_add(mask) & !mask;
    symbol.size = size;
    section.size = symbol.value.wrapping_add(size);
    if !bss {
        extend_data(&mut section.bytes, section.size)?;
        let mut addresses = Vec::new();
        write_global(
            program,
            global,
            &mut section.bytes,
            symbol.value,
            &mut addresses,
        )?;
        for fix in &addresses {
            vector::push(
                &mut section.relocations,
                obj::Relocation {
                    offset: symbol.value.wrapping_add(fix.offset),
                    r#type: Abs64,
                    symbol: *checked_entry(symbols, fix.target)?,
                    addend: fix.addend,
                },
            )?;
        }
    }
    Ok(())
}

fn create_symbols(
    program: &Program,
    canonical: &[SymbolId],
    symbols: &mut [u32],
    object: &mut obj::ObjectFile,
    host: bool,
) -> Result<(), BadAlloc> {
    let mut builtins = OrderedMap::new();
    if host {
        for pair in &kHostBuiltins {
            let id = program.names().find_bytes(pair[0].to_bytes());
            if id != 0 {
                builtins.emplace_owned(id, pair[1])?;
            }
        }
    }
    for &id in &program.order {
        if canonical[id as usize] != id {
            continue;
        }
        let src = &program.symbols[id as usize];
        let name = if src.metadata.object != 0 {
            src.metadata.object
        } else {
            src.name
        };
        let mut sym = obj::Symbol::default();
        let builtin = builtins.find(&src.metadata.object);
        sym.name = if let Some(builtin) = builtin {
            object.add_string(builtin.to_bytes())?
        } else {
            object.add_string(program.spelling_bytes(name))?
        };
        sym.binding = if src.metadata.facts.binding == SBM_INTERNAL {
            obj::Binding::Local
        } else if src.metadata.facts.binding == SBM_WEAK {
            obj::Binding::Weak
        } else {
            obj::Binding::Global
        };
        sym.visibility = match src.metadata.facts.visibility {
            SV_DEFAULT => obj::Visibility::Default,
            SV_INTERNAL => obj::Visibility::Internal,
            SV_HIDDEN => obj::Visibility::Hidden,
            SV_PROTECTED => obj::Visibility::Protected,
            _ => unreachable!("validated LowIR symbol visibility"),
        };
        sym.r#type = if src.metadata.facts.storage == GSM_THREAD_LOCAL {
            obj::SymbolType::Tls
        } else if is_function_kind(src.kind) {
            obj::SymbolType::Function
        } else {
            obj::SymbolType::Object
        };
        if src.kind == SymbolKind::GlobalDeclaration
            && sym.binding == obj::Binding::Weak
            && sym.r#type == obj::SymbolType::Object
            && !is_darwin(program.target)
        {
            sym.r#type = obj::SymbolType::None;
        }
        symbols[id as usize] = object.add_symbol(&sym)?;
    }
    for &id in &program.order {
        if canonical[id as usize] != kNoId {
            symbols[id as usize] = symbols[canonical[id as usize] as usize];
        }
    }
    Ok(())
}

fn aliases(program: &Program, symbols: &[u32], object: &mut obj::ObjectFile) -> Result<(), Error> {
    let mut pending = Vec::new();
    vector::assign_copy(&mut pending, &program.aliases)?;
    for &id in &program.order {
        let src = &program.symbols[id as usize];
        if src.metadata.facts.flags & SF_KEEP_ALIAS.0 != 0
            && src.metadata.object != 0
            && src.name != src.metadata.object
            && symbols[id as usize] != kNoId
            && object.symbols[symbols[id as usize] as usize].section != obj::kUndefinedSection
        {
            vector::push(
                &mut pending,
                ObjectAlias {
                    object: src.name,
                    target: id,
                },
            )?;
        }
    }
    if pending.is_empty() {
        return Ok(());
    }
    let mut names = OrderedMap::<ByteString, u32>::new();
    for i in 1..object.symbols.len() as u32 {
        let offset = object.symbols[i as usize].name as usize;
        let name = CStr::from_bytes_until_nul(&object.strings[offset..])
            .unwrap()
            .to_bytes();
        names.emplace_copy(name, || Ok::<_, Error>((ByteString::from_bytes(name)?, i)))?;
    }
    for item in &pending {
        let target = *checked_entry(symbols, item.target)?;
        if target == kNoId || object.symbols[target as usize].section == obj::kUndefinedSection {
            return Err(BackendError::from_cstr(c"undefined AArch64 object alias target")?.into());
        }
        let name = program.spelling_cstr(item.object).to_bytes();
        let bytes = program.spelling_bytes(item.object);
        let mut alias = object.symbols[target as usize];
        let found = names.find_ref_by(|key| key.as_bytes().cmp(name)).copied();
        if let Some(found) = found {
            let existing = &mut object.symbols[found as usize];
            if existing.section == obj::kUndefinedSection {
                alias.name = existing.name;
                alias.binding = existing.binding;
                *existing = alias;
            }
        } else {
            alias.name = object.add_string(bytes)?;
            let index = object.add_symbol(&alias)?;
            names.emplace_copy(name, || {
                Ok::<_, Error>((ByteString::from_bytes(name)?, index))
            })?;
        }
    }
    Ok(())
}

// Only previously emitted local leaf definitions can promise more than the ABI.
fn untouched_callers(function: &Function) -> u32 {
    let mut mask = kLeafKept;
    for inst in &function.code {
        if matches!(inst.op, Op::Bl | Op::Blr | Op::Br | Op::Svc)
            || (inst.op == Op::B && inst.fixup != Fixup::Block)
            || inst.fixup == Fixup::Resume
        {
            return 0;
        }
        let word = inst.op.0 | inst.rd | (inst.rn << 5) | (inst.rm << 16) | inst.field;
        mask &= !((1 << (word & 31))
            | (1 << ((word >> 5) & 31))
            | (1 << ((word >> 10) & 31))
            | (1 << ((word >> 16) & 31)));
        if mask == 0 {
            break;
        }
    }
    mask
}

pub fn compile_object(
    program: &mut Program,
    object: &mut obj::ObjectFile,
    (level, pic): (i32, bool),
    mut dump: Option<&mut ByteString>,
    ObjectOptions {
        function_sections,
        host,
        minimize_size,
        contract_float,
        fixed_x18,
        general_regs_only,
        loaded,
        movable,
        unwind_tables,
    }: ObjectOptions,
) -> Result<(), Error> {
    prepare_object(program, object)?;
    let program: &Program = program;
    let mut canonical = Vec::new();
    if object_identities(program, &mut canonical)? != kNoId {
        return Err(BackendError::from_cstr(c"conflicting AArch64 object definitions")?.into());
    }
    let mut symbols = Vec::new();
    vector::resize(&mut symbols, program.symbols.len(), kNoId)?;
    create_symbols(program, &canonical, &mut symbols, object, host)?;
    let mut leaf_registers = Vec::new();
    vector::resize(
        &mut leaf_registers,
        if level >= 2 { program.symbols.len() } else { 0 },
        0,
    )?;
    let mut assembly = None;
    let mut placements = Vec::new();
    if !program.assembly.is_null() {
        if object.assembly_text {
            emit_file_assembly(program, &symbols, object)?;
        } else {
            assembly = Some(Owned::try_new_with(|| {
                AssemblyEnvironment::new(program, Some(prepare_global_assembly))
            })?);
        }
    }
    let code = object.add_section_name(c".text", obj::SectionKind::Text, 4)?;
    let eh = if unwind_tables {
        object.add_section_name(c".eh_frame", obj::SectionKind::Rodata, 8)?
    } else {
        kNoId
    };
    let darwin = is_darwin(program.target);
    let code_symbol = if darwin {
        kNoId
    } else {
        add_section_symbol(object, code)?
    };
    let mut weak_groups = Vec::new();
    let mut sections = ExplicitSections::new();
    for &id in &program.order {
        let src = &program.symbols[id as usize];
        if canonical[id as usize] != id {
            continue;
        }
        if src.kind == SymbolKind::GlobalDefinition {
            define_global(program, id, &symbols, object, host, &mut sections)?;
        }
        if src.kind != SymbolKind::FunctionDefinition {
            continue;
        }
        let mut function = Function::default();
        let body = program.functions[src.detail as usize].body.get().unwrap();
        let has_assembly = !program.assembly.is_null()
            && body.instructions.iter().any(|inst| inst.op == Opcode::Asm);
        let index = symbols[id as usize];
        let demand = assembly.as_mut().map(Owned::get_mut);
        Selector::new(
            program,
            id,
            &mut function,
            (if has_assembly { level.min(1) } else { level }, pic),
            &leaf_registers,
            crate::aarch64_frame_cpp::InstructionOptions {
                minimize_size,
                contract_float,
                fixed_x18,
                general_regs_only,
                loaded,
                movable,
            },
            (demand, index),
        )
        .run()?;
        if level >= 2
            && src.metadata.facts.binding == SBM_INTERNAL
            && function.exceptions.is_null()
            && !has_assembly
        {
            leaf_registers[id as usize] = untouched_callers(&function);
        }
        let resume = if function.needs_resume {
            external_symbol(object, c"_Unwind_Resume")?
        } else {
            kNoId
        };
        let offset = object.symbols[index as usize].name as usize;
        let name = CStr::from_bytes_until_nul(&object.strings[offset..]).unwrap();
        if let Some(dump) = dump.as_deref_mut() {
            dump_function(&function, program, name, dump)?;
        }
        let comdat = !darwin
            && src.metadata.facts.binding == SBM_WEAK
            && src.metadata.facts.flags & SF_REPLACEABLE.0 == 0;
        let first_section = object.sections.len();
        object.symbols[index as usize].section = if src.metadata.section != 0 && !darwin {
            if comdat {
                let spelling = program.spelling_cstr(src.metadata.section);
                object.add_section_name(spelling, obj::SectionKind::Text, 4)?
            } else {
                explicit_section(
                    program,
                    src.metadata.section,
                    obj::SectionKind::Text,
                    4,
                    object,
                    &mut sections,
                )?
            }
        } else if function_sections {
            let name = ByteString::concat(b".text.", name.to_bytes())?;
            object.add_section_name(
                CStr::from_bytes_until_nul(name.as_bytes_with_nul()).unwrap(),
                obj::SectionKind::Text,
                4,
            )?
        } else if comdat || has_assembly {
            object.add_section_name(c".text", obj::SectionKind::Text, 4)?
        } else {
            code
        };
        let section_index = object.symbols[index as usize].section;
        let section = &mut object.sections[section_index as usize];
        if level >= 2 && !darwin && !minimize_size && !has_assembly {
            place_short_loops(&function, section)?;
        }
        let start = section.bytes.len() as u64;
        object.symbols[index as usize].value = start;
        encode(
            &function,
            &symbols,
            object,
            section_index,
            resume,
            assembly.as_ref().map(|_| &mut placements),
        )?;
        for &symbol in &function.assembly_symbols {
            vector::push(
                &mut object.assembly_symbols,
                *checked_entry(&symbols, symbol)?,
            )?;
        }
        object.symbols[index as usize].size =
            (object.sections[section_index as usize].bytes.len() as u64).wrapping_sub(start);
        for label in &body.code_labels {
            let entry = &mut object.symbols[symbols[label.symbol as usize] as usize];
            entry.section = section_index;
            entry.value =
                start.wrapping_add(u64::from(*checked_entry(&function.labels, label.block)?) * 4);
            entry.r#type = obj::SymbolType::None;
        }
        if (!has_assembly || assembly.is_some())
            && (unwind_tables || !function.exceptions.is_null())
        {
            let unwind = if comdat { kNoId } else { eh };
            emit_unwind(
                &function,
                index,
                code_symbol,
                unwind,
                &symbols,
                object,
                darwin,
            )?;
        } else if !function.exceptions.is_null() {
            return Err(BackendError::from_cstr(
                c"AArch64 source assembly with C++ unwind regions is unsupported",
            )?
            .into());
        }
        if comdat {
            let mut group = obj::Group {
                signature: index,
                sections: Vec::new(),
            };
            for k in first_section..object.sections.len() {
                vector::push(&mut group.sections, k as u32)?;
            }
            vector::push(&mut weak_groups, group)?;
        }
        emit_startup_symbols(src.metadata.facts.role, index, object)?;
    }
    if let Some(assembly) = &mut assembly {
        emit_assembly_items(
            object,
            program,
            program.target,
            &symbols,
            assembly.get_mut(),
            false,
        )?;
    }
    aliases(program, &symbols, object)?;
    finish_object(object, &mut weak_groups, &placements, &symbols)
}

fn finish_object(
    object: &mut obj::ObjectFile,
    weak_groups: &mut [obj::Group],
    placements: &[super::aarch64_mir_h::AssemblyPlacement],
    symbols: &[u32],
) -> Result<(), Error> {
    if !weak_groups.is_empty() {
        let mut exported = Vec::new();
        vector::resize(&mut exported, object.sections.len(), 0u32)?;
        for symbol in &object.symbols {
            if symbol.binding != obj::Binding::Local && (symbol.section as usize) < exported.len() {
                exported[symbol.section as usize] =
                    exported[symbol.section as usize].wrapping_add(1);
            }
        }
        for group in weak_groups {
            if exported[object.symbols[group.signature as usize].section as usize] == 1 {
                for &index in &group.sections {
                    object.sections[index as usize].group = object.groups.len() as u32;
                }
                vector::push_with(&mut object.groups, || {
                    Ok::<_, BadAlloc>(obj::Group {
                        signature: group.signature,
                        sections: std::mem::take(&mut group.sections),
                    })
                })?;
            }
        }
    }
    if !placements.is_empty() {
        let result = (|| -> Result<(), EnvironmentError> {
            let mut place = InlineModulePlacement::new(object)?;
            for packet in placements {
                place.append(
                    packet.module.as_deref().unwrap(),
                    packet.section,
                    packet.offset,
                    symbols,
                    &[],
                )?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => {}
            Err(EnvironmentError::Native(error)) => return Err(error),
            Err(EnvironmentError::Module(module)) => match module.into_kind() {
                ModuleErrorKind::Native(error) => return Err(error),
                ModuleErrorKind::Allocation(error) => {
                    return Err(error.into());
                }
                ModuleErrorKind::String(error) => return Err(error.into()),
                ModuleErrorKind::Assembly(error) => {
                    return Err(assembly_diagnostic(
                        b"assembly line ",
                        error.line,
                        error.message.as_bytes(),
                    ));
                }
            },
        }
    }
    Ok(())
}

fn emit_startup_symbols(
    role: super::ir_symbol_model_h::SymbolRole,
    index: u32,
    object: &mut obj::ObjectFile,
) -> Result<(), Error> {
    if role == SR_INIT || role == SR_FINI {
        let init = role == SR_INIT;
        let section = object.add_section_name(
            if init { c".init_array" } else { c".fini_array" },
            if init {
                obj::SectionKind::InitArray
            } else {
                obj::SectionKind::FiniArray
            },
            8,
        )?;
        let startup = &mut object.sections[section as usize];
        startup.size = 8;
        vector::resize(&mut startup.bytes, 8, 0)?;
        vector::push(
            &mut startup.relocations,
            obj::Relocation {
                offset: 0,
                r#type: Abs64,
                symbol: index,
                addend: 0,
            },
        )?;
    }
    if role == SR_ENTRY
        && CStr::from_bytes_until_nul(
            &object.strings[object.symbols[index as usize].name as usize..],
        )
        .unwrap()
            != c"main"
    {
        let mut entry = object.symbols[index as usize];
        entry.name = object.add_string(b"main")?;
        object.add_symbol(&entry)?;
    }

    Ok(())
}

fn prepare_object(program: &mut Program, object: &mut obj::ObjectFile) -> Result<(), Error> {
    if program.explicit_target && !is_aarch64(program.target) {
        return Err(BackendError::from_cstr(c"input and output target profiles differ")?.into());
    }
    if program
        .assembly
        .get()
        .is_some_and(|assembly| !assembly.globals.is_empty())
        && !object.assembly_text
        && is_darwin(program.target)
    {
        return Err(BackendError::from_cstr(
            c"integrated AArch64 Mach-O module assembly is unavailable",
        )?
        .into());
    }
    if program
        .assembly
        .get()
        .is_some_and(|assembly| !assembly.functions.is_empty())
        && is_darwin(program.target)
    {
        return Err(BackendError::from_cstr(
            c"integrated AArch64 Mach-O naked functions are unavailable",
        )?
        .into());
    }
    object.architecture = Architecture::AArch64;
    if !legalize_wide_helpers(program)? {
        return Err(
            BackendError::from_cstr(c"conflicting AArch64 arithmetic helper identity")?.into(),
        );
    }
    order_as_written(program)?;

    Ok(())
}

pub struct ObjectOptions {
    pub function_sections: bool,
    pub host: bool,
    pub minimize_size: bool,
    pub contract_float: bool,
    pub fixed_x18: bool,
    pub general_regs_only: bool,
    /// Whether the object may become part of a library that a program loads.
    pub loaded: bool,
    /// Whether the object may become part of a program that can move.
    pub movable: bool,
    pub unwind_tables: bool,
}
