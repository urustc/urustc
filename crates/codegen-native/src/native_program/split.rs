//! Partition an installed library before ELF encoding. Pulling in one
//! exported routine should not make the linker discard thousands of
//! unrelated functions. Only move self-contained text sections with no
//! incoming references except their own plain unwind entry.

use crate::codegen_error::Error;
use crate::compat::vector;
use crate::elf_object_writer_cpp::encode_elf_object;
use crate::object_file_h::*;

// Amortize the ELF tables and archive member headers across nearby functions.
const GROUP: usize = 64;
const MINIMUM: usize = GROUP * 16;

#[derive(Default, Clone, Copy)]
struct Candidate {
    function: u32,
    section_symbol: u32,
    blocked: bool,
    has_frame: bool,
}

impl Candidate {
    fn eligible(self) -> bool {
        self.has_frame && !self.blocked && self.function != 0 && self.section_symbol != 0
    }
}

fn candidates(object: &ObjectFile, frame: usize) -> Result<Vec<Candidate>, Error> {
    let mut parts = Vec::new();
    vector::assign(&mut parts, object.sections.len(), Candidate::default())?;
    for (index, symbol) in object.symbols.iter().enumerate().skip(1) {
        let Some(part) = parts.get_mut(symbol.section as usize) else {
            continue;
        };
        let section = &object.sections[symbol.section as usize];
        match (symbol.binding, symbol.r#type) {
            (Binding::Global, SymbolType::Function)
                if part.function == 0 && symbol.value == 0 && symbol.size == section.size =>
            {
                part.function = index as u32;
            }
            (Binding::Local, SymbolType::Section)
                if part.section_symbol == 0 && symbol.value == 0 =>
            {
                part.section_symbol = index as u32;
            }
            _ => part.blocked = true,
        }
    }
    for (index, section) in object.sections.iter().enumerate() {
        if index == frame {
            for rel in &section.relocations {
                let target = object.symbols[rel.symbol as usize].section;
                let part = &mut parts[target as usize];
                part.blocked |= part.has_frame;
                part.has_frame = true;
            }
            continue;
        }
        if section.kind != SectionKind::Text
            || !section.relocations.is_empty()
            || !object.strings[section.name as usize..].starts_with(b".text\0")
        {
            parts[index].blocked = true;
        }
        for rel in &section.relocations {
            let target = object.symbols[rel.symbol as usize].section;
            if let Some(other) = parts.get_mut(target as usize) {
                other.blocked = true;
            }
        }
    }
    Ok(parts)
}

// The host encoder puts the PC relocation immediately after the length
// and CIE pointer of each FDE. Restrict this fast path to a single CIE and
// a single PC relocation per record. Leave personality/LSDA tables alone.
fn plain_frames(object: &ObjectFile, frame: &Section) -> Option<usize> {
    let bytes = &frame.bytes;
    let word = |at| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize);
    let first = word(0)? + 4;
    if word(4)? != 0 || first > bytes.len() {
        return None;
    }
    let mut at = first;
    for rel in &frame.relocations {
        if rel.r#type != R_X86_64_PC32
            || rel.offset != (at + 8) as u64
            || rel.addend != 0
            || object.symbols[rel.symbol as usize].r#type != SymbolType::Section
            || object.symbols[rel.symbol as usize].section as usize >= object.sections.len()
            || word(at + 4)? != at + 4
        {
            return None;
        }
        at += 4 + word(at)?;
    }
    (at == bytes.len()).then_some(first)
}

fn append_frame(to: &mut Section, record: &[u8], mut rel: Relocation) -> Result<(), Error> {
    let pointer = to.bytes.len() + 4;
    vector::insert_copy(&mut to.bytes, record)?;
    to.bytes[pointer..pointer + 4].copy_from_slice(&(pointer as u32).to_le_bytes());
    rel.offset = (pointer + 4) as u64;
    vector::push(&mut to.relocations, rel)?;
    to.size = to.bytes.len() as u64;
    Ok(())
}

fn compact(object: &mut ObjectFile, moved: &[bool]) -> Result<(), Error> {
    let mut sections = Vec::new();
    let mut symbols = Vec::new();
    vector::assign(&mut sections, object.sections.len(), 0u32)?;
    vector::assign(&mut symbols, object.symbols.len(), 0u32)?;
    let mut next = 0;
    for (new, &taken) in sections.iter_mut().zip(moved) {
        if !taken {
            *new = next;
            next += 1;
        }
    }
    let mut index = 0;
    object.sections.retain(|_| {
        index += 1;
        !moved[index - 1]
    });
    let mut index = 0;
    let mut next = 0;
    object.symbols.retain_mut(|symbol| {
        let old = index;
        index += 1;
        if let Some(&section) = sections.get(symbol.section as usize) {
            if moved[symbol.section as usize] {
                return false;
            }
            symbol.section = section;
        }
        symbols[old] = next;
        next += 1;
        true
    });
    for section in &mut object.sections {
        for rel in &mut section.relocations {
            rel.symbol = symbols[rel.symbol as usize];
        }
    }
    Ok(())
}

pub(super) fn split(object: &mut ObjectFile, members: &mut Vec<Vec<u8>>) -> Result<(), Error> {
    if object.sections.len() < MINIMUM
        || !object.groups.is_empty()
        || object
            .sections
            .iter()
            .any(|s| s.link_order != 0 || s.group != kNoGroup)
    {
        return Ok(());
    }
    let Some(index) = object
        .sections
        .iter()
        .position(|s| object.strings[s.name as usize..].starts_with(b".eh_frame\0"))
    else {
        return Ok(());
    };
    let Some(first) = plain_frames(object, &object.sections[index]) else {
        return Ok(());
    };
    let parts = candidates(object, index)?;
    if parts.iter().filter(|p| p.eligible()).count() < MINIMUM {
        return Ok(());
    }
    let mut moved = Vec::new();
    vector::assign(&mut moved, parts.len(), false)?;
    let frame = &mut object.sections[index];
    let bytes = std::mem::take(&mut frame.bytes);
    let relocs = std::mem::take(&mut frame.relocations);
    vector::insert_copy(&mut frame.bytes, &bytes[..first])?;
    frame.size = first as u64;
    let mut member = ObjectFile::new()?;
    let mut count = 0;
    let mut frame_id = 0;
    for (i, &rel) in relocs.iter().enumerate() {
        let at = rel.offset as usize - 8;
        let end = relocs
            .get(i + 1)
            .map_or(bytes.len(), |r| r.offset as usize - 8);
        let record = &bytes[at..end];
        let section = object.symbols[rel.symbol as usize].section as usize;
        let part = parts[section];
        if !part.eligible() {
            append_frame(&mut object.sections[index], record, rel)?;
            continue;
        }
        if count == 0 {
            frame_id = member.add_section_name(c".eh_frame", SectionKind::Rodata, 8)? as usize;
            vector::insert_copy(&mut member.sections[frame_id].bytes, &bytes[..first])?;
        }
        moved[section] = true;
        let mut text = std::mem::take(&mut object.sections[section]);
        text.name = member.add_string(c".text".to_bytes())?;
        let number = member.sections.len() as u32;
        vector::push(&mut member.sections, text)?;
        let local = member.add_symbol(&Symbol {
            section: number,
            name: 0,
            ..object.symbols[part.section_symbol as usize]
        })?;
        let name = member.add_string(object.symbol_name_cstr(part.function).to_bytes())?;
        member.add_symbol(&Symbol {
            section: number,
            name,
            ..object.symbols[part.function as usize]
        })?;
        append_frame(
            &mut member.sections[frame_id],
            record,
            Relocation {
                symbol: local,
                ..rel
            },
        )?;
        count += 1;
        if count == GROUP {
            vector::push(members, Vec::new())?;
            encode_elf_object(&member, members.last_mut().unwrap())?;
            member = ObjectFile::new()?;
            count = 0;
        }
    }
    if count != 0 {
        vector::push(members, Vec::new())?;
        encode_elf_object(&member, members.last_mut().unwrap())?;
    }
    compact(object, &moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host_unwind_cpp::{encode_cie, encode_fde};

    #[test]
    fn referenced_code_and_its_frame_stay_in_the_primary_member() {
        let mut file = ObjectFile::new().unwrap();
        let frame = file
            .add_section_name(c".eh_frame", SectionKind::Rodata, 8)
            .unwrap() as usize;
        encode_cie(false, &mut file.sections[frame].bytes).unwrap();
        let mut last = 0;
        for i in 0..=MINIMUM {
            let section = file
                .add_section_name(c".text", SectionKind::Text, 1)
                .unwrap();
            let text = &mut file.sections[section as usize];
            text.bytes.push(0xc3);
            text.size = 1;
            let name = file.add_string(format!("f{i}").as_bytes()).unwrap();
            last = file
                .add_symbol(&Symbol {
                    section,
                    name,
                    size: 1,
                    binding: Binding::Global,
                    r#type: SymbolType::Function,
                    ..Default::default()
                })
                .unwrap();
            let symbol = file
                .add_symbol(&Symbol {
                    section,
                    r#type: SymbolType::Section,
                    ..Default::default()
                })
                .unwrap();
            let f = &mut file.sections[frame];
            let mut pc = 0;
            encode_fde(0, 1, false, (&[], 0), &mut f.bytes, &mut pc, &mut 0).unwrap();
            f.relocations.push(Relocation {
                symbol,
                offset: pc.into(),
                r#type: R_X86_64_PC32,
                addend: 0,
            });
        }
        let data = file
            .add_section_name(c".data", SectionKind::Data, 8)
            .unwrap();
        let refs = &mut file.sections[data as usize];
        refs.bytes.resize(8, 0);
        refs.size = 8;
        refs.relocations.push(Relocation {
            symbol: last,
            r#type: R_X86_64_64,
            offset: 0,
            addend: 0,
        });
        let mut members = Vec::new();
        split(&mut file, &mut members).unwrap();
        assert_eq!(members.len(), MINIMUM / GROUP);
        assert_eq!(file.sections.len(), 4);
        let frame = &file.sections[frame];
        assert_eq!(frame.relocations.len(), 1);
        assert!(plain_frames(&file, frame).is_some());
        let last = file.sections[3].relocations[0].symbol;
        assert_eq!(
            file.symbol_name_cstr(last).to_bytes(),
            format!("f{MINIMUM}").as_bytes()
        );
        assert_eq!(file.symbols[last as usize].section, 2);
    }
}
