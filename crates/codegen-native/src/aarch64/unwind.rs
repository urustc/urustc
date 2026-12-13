//! Translation of dev/src/aarch64/unwind.cpp.
use super::aarch64_link_h::{Abs64, DarwinPointerToGot, Prel32};
use super::aarch64_mir_h::{FrameEvent, FrameRule, Function};
use super::dwarf_bytes_h::DwarfBytes;
use super::host_unwind_cpp::{encode_cie_description, encode_fde_description, encode_lsda};
use super::host_unwind_h::{CieDescription, FdeDescription, LsdaScratch};
use super::lowir_instruction_h::kNoId;
use super::object_file_h::{Binding, ObjectFile, Relocation, SectionKind, Symbol, SymbolType};
use crate::compat::{BadAlloc, vector};
use std::ffi::CStr;

impl Function {
    pub fn frame_rule(&mut self, rule: FrameRule, reg: u32, offset: u32) -> Result<(), BadAlloc> {
        let pc = (self.code.len() as u32).wrapping_mul(4);
        vector::push(
            &mut self.frame_events,
            FrameEvent {
                pc,
                rule,
                reg,
                offset,
            },
        )
    }
}

pub fn external_symbol(object: &mut ObjectFile, name: &CStr) -> Result<u32, BadAlloc> {
    let bytes = name.to_bytes_with_nul();
    for (i, symbol) in object.symbols.iter().enumerate().skip(1) {
        // Include the terminator so the bounded comparison tests exact
        // C-string equality even when one name is a prefix of another.
        if symbol.binding != Binding::Local
            && object.strings[symbol.name as usize..].starts_with(bytes)
        {
            return Ok(i as u32);
        }
    }
    let defaults = Symbol::default();
    let symbol = Symbol {
        name: object.add_string(name.to_bytes())?,
        binding: Binding::Global,
        r#type: SymbolType::Function,
        ..defaults
    };
    object.add_symbol(&symbol)
}

pub fn add_section_symbol(object: &mut ObjectFile, section: u32) -> Result<u32, BadAlloc> {
    object.add_symbol(&Symbol {
        r#type: SymbolType::Section,
        section,
        ..Symbol::default()
    })
}

fn pointer_cell(object: &mut ObjectFile, target: u32) -> Result<u32, BadAlloc> {
    let index = object.add_section_name(c".data.rel.ro", SectionKind::Data, 8)?;
    let section = &mut object.sections[index as usize];
    vector::resize(&mut section.bytes, 8, 0)?;
    section.size = 8;
    vector::push(
        &mut section.relocations,
        Relocation {
            offset: 0,
            r#type: Abs64,
            symbol: target,
            addend: 0,
        },
    )?;
    add_section_symbol(object, index)
}

fn indirect_field(
    object: &mut ObjectFile,
    offset: u32,
    symbol: u32,
    darwin: bool,
) -> Result<Relocation, BadAlloc> {
    Ok(if darwin {
        Relocation {
            offset: u64::from(offset),
            r#type: DarwinPointerToGot,
            symbol,
            addend: 0,
        }
    } else {
        Relocation {
            offset: u64::from(offset),
            r#type: Prel32,
            symbol: pointer_cell(object, symbol)?,
            addend: 0,
        }
    })
}

fn exception_table(
    function: &Function,
    symbols: &[u32],
    object: &mut ObjectFile,
    darwin: bool,
) -> Result<u32, BadAlloc> {
    if function.exceptions.is_null() {
        return Ok(kNoId);
    }
    let mut bytes = Vec::new();
    let mut types = Vec::new();
    let mut scratch = LsdaScratch::default();
    let tables = &function.exceptions.get().unwrap().tables;
    if !encode_lsda(
        &function.sites,
        &function.pads,
        tables,
        &mut bytes,
        &mut types,
        &mut scratch,
    )? {
        return Ok(kNoId);
    }
    let index = object.add_section_name(c".gcc_except_table", SectionKind::Rodata, 4)?;
    object.sections[index as usize].size = bytes.len() as u64;
    object.sections[index as usize].bytes = bytes;
    for entry in &types {
        let relocation =
            indirect_field(object, entry.offset, symbols[entry.r#type as usize], darwin)?;
        vector::push(&mut object.sections[index as usize].relocations, relocation)?;
    }
    add_section_symbol(object, index)
}

pub fn emit_unwind(
    function: &Function,
    symbol: u32,
    shared_code_symbol: u32,
    shared_section: u32,
    symbols: &[u32],
    object: &mut ObjectFile,
    darwin: bool,
) -> Result<(), BadAlloc> {
    let lsda = exception_table(function, symbols, object, darwin)?;
    let handler = lsda != kNoId;
    let personality = if handler {
        external_symbol(object, c"__gxx_personality_v0")?
    } else {
        kNoId
    };
    let cell = if handler && !darwin {
        pointer_cell(object, personality)?
    } else {
        personality
    };
    let section_index = if handler || shared_section == kNoId {
        object.add_section_name(c".eh_frame", SectionKind::Rodata, 8)?
    } else {
        shared_section
    } as usize;
    let section = &mut object.sections[section_index];
    if section.bytes.is_empty() {
        let defaults = CieDescription::default();
        let mut cie = CieDescription {
            return_column: 30,
            initial: false,
            ..defaults
        };
        vector::insert_copy(&mut cie.initial_rules, &[0x0c, 31, 0])?;
        cie.personality = handler;
        cie.lsda_encoding = if handler { 0x1b } else { 0xff };
        let field = encode_cie_description(&cie, &mut section.bytes)?;
        if handler {
            vector::push(
                &mut section.relocations,
                Relocation {
                    offset: u64::from(field),
                    r#type: if darwin { DarwinPointerToGot } else { Prel32 },
                    symbol: cell,
                    addend: 0,
                },
            )?;
        }
    }
    let mut pc = 0;
    let mut rules = Vec::new();
    let mut bytes = DwarfBytes::new(&mut rules);
    for event in &function.frame_events {
        let delta = event.pc.wrapping_sub(pc);
        // The direct writes go through the writer's borrow of rules.
        {
            if delta != 0 && delta < 64 {
                vector::push(bytes.bytes_, (0x40 | delta) as u8)?;
            } else if delta != 0 {
                vector::push(bytes.bytes_, 0x04)?; // DW_CFA_advance_loc4
                bytes.fixed(u64::from(delta), 4)?;
            }
            pc = event.pc;
            match event.rule {
                FrameRule::Register => {
                    vector::push(bytes.bytes_, 0x0d)?; // DW_CFA_def_cfa_register
                    bytes.uleb(u64::from(event.reg))?;
                }
                FrameRule::Offset => {
                    vector::push(bytes.bytes_, 0x0e)?;
                    bytes.uleb(u64::from(event.offset))?;
                }
                FrameRule::Save => {
                    if event.reg < 64 {
                        vector::push(bytes.bytes_, (0x80 | event.reg) as u8)?;
                    } else {
                        vector::push(bytes.bytes_, 0x05)?; // DW_CFA_offset_extended
                        bytes.uleb(u64::from(event.reg))?;
                    }
                    bytes.uleb(u64::from(event.offset / 8))?;
                }
                FrameRule::Restore => {
                    if event.reg < 64 {
                        vector::push(bytes.bytes_, (0xc0 | event.reg) as u8)?;
                    } else {
                        vector::push(bytes.bytes_, 0x06)?; // DW_CFA_restore_extended
                        bytes.uleb(u64::from(event.reg))?;
                    }
                }
                FrameRule::RememberState => vector::push(bytes.bytes_, 0x0a)?,
                FrameRule::RestoreState => vector::push(bytes.bytes_, 0x0b)?,
            }
        }
    }
    let (mut pc_field, mut lsda_field) = (0, 0);
    let description = FdeDescription {
        code_bytes: (function.code.len() as u32).wrapping_mul(4),
        lsda_encoding: if handler { 0x1b } else { 0xff },
        ..FdeDescription::default()
    };
    encode_fde_description(
        &description,
        &rules,
        rules.len(),
        &mut section.bytes,
        &mut pc_field,
        &mut lsda_field,
    )?;
    // ELF unwind ranges name the local code section even for preemptible functions.
    let mut start = Relocation {
        offset: u64::from(pc_field),
        r#type: Prel32,
        symbol,
        addend: 0,
    };
    if !darwin {
        let code_section = object.symbols[symbol as usize].section;
        start.addend = object.symbols[symbol as usize].value as i64;
        start.symbol = if code_section == object.symbols[shared_code_symbol as usize].section {
            shared_code_symbol
        } else {
            add_section_symbol(object, code_section)?
        };
    }
    let section = &mut object.sections[section_index];
    vector::push(&mut section.relocations, start)?;
    if handler {
        vector::push(
            &mut section.relocations,
            Relocation {
                offset: u64::from(lsda_field),
                r#type: Prel32,
                symbol: lsda,
                addend: 0,
            },
        )?;
    }
    section.size = section.bytes.len() as u64;
    Ok(())
}
