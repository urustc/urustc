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
    // A group signature and every link-order target must stay local to
    // their users. Their indices are remapped with the relocations below.
    for group in &object.groups {
        let owner = object.symbols[group.signature as usize].section;
        if let Some(part) = parts.get_mut(owner as usize) {
            part.blocked = true;
        }
        for &section in &group.sections {
            parts[section as usize].blocked = true;
        }
    }
    for (index, section) in object.sections.iter().enumerate() {
        if section.link_order != 0 {
            parts[section.link_order as usize].blocked = true;
        }
        if section.group != kNoGroup || section.link_order != 0 {
            parts[index].blocked = true;
        }
        if index == frame {
            // The frame layout has already been checked. A plain FDE
            // refers back to offset zero. The personality CIE and every
            // relocation associated with it remain in the primary member.
            for rel in &section.relocations {
                let target = object.symbols[rel.symbol as usize].section;
                let Some(part) = parts.get_mut(target as usize) else {
                    continue;
                };
                let pointer = rel.offset as usize - 4;
                part.blocked |= part.has_frame || word(&section.bytes, pointer) != Some(pointer);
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

// The host encoder emits a plain CIE, optionally a personality CIE,
// then the FDEs, each with a PC relocation and optionally an LSDA.
struct Frames {
    plain_end: usize,
    header_end: usize,
    header_relocs: usize,
}

fn word(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize)
}

fn frames(object: &ObjectFile, frame: &Section) -> Option<Frames> {
    let bytes = &frame.bytes;
    let plain_end = word(bytes, 0)? + 4;
    if word(bytes, 4)? != 0 || bytes.get(9..12)? != b"zR\0" {
        return None;
    }
    let mut at = plain_end;
    let mut relocs = frame.relocations.iter();
    if word(bytes, at + 4)? == 0 {
        let personality = relocs.next()?;
        let end = at + 4 + word(bytes, at)?;
        if bytes.get(at + 9..at + 14)? != b"zPLR\0"
            || !(at..end).contains(&(personality.offset as usize))
        {
            return None;
        }
        at = end;
    }
    let header = Frames {
        plain_end,
        header_end: at,
        header_relocs: frame.relocations.len() - relocs.len(),
    };
    while let Some(rel) = relocs.next() {
        let end = at + 4 + word(bytes, at)?;
        if rel.r#type != R_X86_64_PC32
            || rel.offset != (at + 8) as u64
            || rel.addend != 0
            || object.symbols[rel.symbol as usize].r#type != SymbolType::Section
            || object.symbols[rel.symbol as usize].section as usize >= object.sections.len()
            || end < at + 12
        {
            return None;
        }
        let cie = (at + 4).checked_sub(word(bytes, at + 4)?)?;
        if cie != 0
            && (cie != plain_end
                || header.header_relocs == 0
                || !(at + 12..end).contains(&(relocs.next()?.offset as usize)))
        {
            return None;
        }
        at = end;
    }
    (at == bytes.len()).then_some(header)
}

fn append_frame(
    to: &mut Section,
    record: &[u8],
    rels: &[Relocation],
    cie: usize,
) -> Result<(), Error> {
    let start = to.bytes.len();
    vector::insert_copy(&mut to.bytes, record)?;
    let pointer = start + 4;
    to.bytes[pointer..pointer + 4].copy_from_slice(&((pointer - cie) as u32).to_le_bytes());
    for mut rel in rels.iter().copied() {
        rel.offset = (start + 8) as u64 + (rel.offset - rels[0].offset);
        vector::push(&mut to.relocations, rel)?;
    }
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
    for group in &mut object.groups {
        group.signature = symbols[group.signature as usize];
        for id in &mut group.sections {
            *id = sections[*id as usize];
        }
    }
    for section in &mut object.sections {
        section.link_order = sections[section.link_order as usize];
        for rel in &mut section.relocations {
            rel.symbol = symbols[rel.symbol as usize];
        }
    }
    Ok(())
}

pub(super) fn split(object: &mut ObjectFile, members: &mut Vec<Vec<u8>>) -> Result<(), Error> {
    if object.sections.len() < MINIMUM || object.assembly_text {
        return Ok(());
    }
    let Some(index) = object
        .sections
        .iter()
        .position(|s| object.strings[s.name as usize..].starts_with(b".eh_frame\0"))
    else {
        return Ok(());
    };
    let Some(header) = frames(object, &object.sections[index]) else {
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
    vector::insert_copy(&mut frame.bytes, &bytes[..header.header_end])?;
    vector::insert_copy(&mut frame.relocations, &relocs[..header.header_relocs])?;
    frame.size = header.header_end as u64;
    let mut member = ObjectFile::new()?;
    let mut count = 0;
    let mut frame_id = 0;
    let mut i = header.header_relocs;
    while i < relocs.len() {
        let rel = relocs[i];
        let at = rel.offset as usize - 8;
        // These offsets and the number of relocations were checked by frames().
        let end = at + 4 + word(&bytes, at).unwrap();
        let cie = at + 4 - word(&bytes, at + 4).unwrap();
        let first = i;
        i += if cie == 0 { 1 } else { 2 };
        let record = &bytes[at..end];
        let section = object.symbols[rel.symbol as usize].section as usize;
        let part = parts[section];
        if !part.eligible() || cie != 0 {
            append_frame(&mut object.sections[index], record, &relocs[first..i], cie)?;
            continue;
        }
        if count == 0 {
            frame_id = member.add_section_name(c".eh_frame", SectionKind::Rodata, 8)? as usize;
            vector::insert_copy(
                &mut member.sections[frame_id].bytes,
                &bytes[..header.plain_end],
            )?;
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
            &[Relocation {
                symbol: local,
                ..rel
            }],
            0,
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
        exercise_split(false);
    }

    #[test]
    fn personality_and_ordered_lsda_survive_plain_frame_extraction() {
        exercise_split(true);
    }

    fn exercise_split(mixed: bool) {
        let mut file = ObjectFile::new().unwrap();
        let frame = file
            .add_section_name(c".eh_frame", SectionKind::Rodata, 8)
            .unwrap() as usize;
        encode_cie(false, &mut file.sections[frame].bytes).unwrap();
        let personality = file.sections[frame].bytes.len() as u32;
        if mixed {
            let offset = encode_cie(true, &mut file.sections[frame].bytes).unwrap();
            file.sections[frame].relocations.push(Relocation {
                symbol: 0,
                offset: offset.into(),
                r#type: R_X86_64_PC32,
                addend: 0,
            });
        }
        let mut last = 0;
        let mut lsda = 0;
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
            let exceptional = mixed && i == MINIMUM;
            encode_fde(
                if exceptional { personality } else { 0 },
                1,
                exceptional,
                (&[], 0),
                &mut f.bytes,
                &mut pc,
                &mut lsda,
            )
            .unwrap();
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
        if mixed {
            let table = file
                .add_section_name(c".gcc_except_table", SectionKind::Rodata, 4)
                .unwrap();
            file.sections[table as usize].link_order = file.symbols[last as usize].section;
            let symbol = file
                .add_symbol(&Symbol {
                    section: table,
                    r#type: SymbolType::Section,
                    ..Default::default()
                })
                .unwrap();
            let cell = file
                .add_symbol(&Symbol {
                    section: data,
                    binding: Binding::Global,
                    ..Default::default()
                })
                .unwrap();
            file.sections[data as usize].group = 0;
            file.groups.push(Group {
                signature: cell,
                sections: vec![data],
            });
            let rels = &mut file.sections[frame].relocations;
            rels[0].symbol = cell;
            rels.push(Relocation {
                symbol,
                offset: lsda.into(),
                r#type: R_X86_64_PC32,
                addend: 0,
            });
        }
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
        assert_eq!(file.sections.len(), if mixed { 5 } else { 4 });
        let frame = &file.sections[frame];
        assert_eq!(frame.relocations.len(), if mixed { 3 } else { 1 });
        if mixed {
            assert_eq!(file.sections[4].link_order, 2);
            assert_eq!(file.groups[0].sections, [3]);
            assert_eq!(file.groups[0].signature, frame.relocations[0].symbol);
            assert_eq!(
                file.symbols[frame.relocations[2].symbol as usize].section,
                4
            );
        }
        assert!(frames(&file, frame).is_some());
        let last = file.sections[3].relocations[0].symbol;
        assert_eq!(
            file.symbol_name_cstr(last).to_bytes(),
            format!("f{MINIMUM}").as_bytes()
        );
        assert_eq!(file.symbols[last as usize].section, 2);
    }
}
