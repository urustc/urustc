//! Translation of dev/src/aarch64/inputs.cpp.
use super::archive_h::{Member, members};
use super::elf_object_h::{decode_elf_object, read_object_bytes};
use super::macho_object_h::decode_macho_object;
use super::object_file_h::{Binding, ObjectFile, kUndefinedSection};
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    ordered_map::OrderedMap,
    vector,
};
use std::ffi::CStr;

fn collect(
    file: &ObjectFile,
    defined: &mut OrderedMap<ByteString, ()>,
    wanted: &mut Vec<ByteString>,
) -> Result<(), StringError> {
    for i in 1..file.symbols.len() {
        let sym = &file.symbols[i];
        if sym.binding == Binding::Local {
            continue;
        }
        if sym.section != kUndefinedSection {
            let bytes = CStr::from_bytes_until_nul(&file.strings[sym.name as usize..])
                .unwrap()
                .to_bytes();
            // The C string forms a temporary std::string before set insertion.
            let name = ByteString::from_bytes(bytes)?;
            defined.insert_set_copy(bytes, || Ok::<_, StringError>(name), false)?;
        } else if sym.binding == Binding::Global {
            let bytes = CStr::from_bytes_until_nul(&file.strings[sym.name as usize..])
                .unwrap()
                .to_bytes();
            vector::emplace_string_bytes(wanted, bytes)?;
        }
    }
    Ok(())
}

pub fn read_input(
    path: &ByteString,
    objects: &mut Vec<ObjectFile>,
    error: &mut ByteString,
    darwin: bool,
) -> Result<bool, StringError> {
    let mut bytes = Vec::new();
    if !read_object_bytes(path, &mut bytes, error)? {
        return Ok(false);
    }
    let decode = if darwin {
        decode_macho_object
    } else {
        decode_elf_object
    };
    if bytes.len() < 8 || &bytes[..8] != b"!<arch>\n" {
        vector::push_with(objects, ObjectFile::new)?;
        let file = objects.last_mut().unwrap();
        file.path.assign(path.as_bytes())?;
        return decode(&bytes, file, error);
    }
    let mut archive_members: Vec<Member> = Vec::new();
    if !members(&bytes, &mut archive_members, error)? {
        let mut message = ByteString::concat(path.as_bytes(), b": ")?;
        message.append(error.as_bytes())?;
        error.move_assign(message);
        return Ok(false);
    }
    let mut candidates = Vec::new();
    vector::reserve_move(&mut candidates, archive_members.len())?;
    for _ in 0..archive_members.len() {
        candidates.push(ObjectFile::new()?);
    }
    let mut index = OrderedMap::<ByteString, usize>::new();
    for (i, member) in archive_members.iter().enumerate() {
        let file = &mut candidates[i];
        let mut name = ByteString::concat(path.as_bytes(), b"(")?;
        name.append(member.name.as_bytes())?;
        name.append(b")")?;
        file.path.move_assign(name);
        let first = member.offset;
        let decoded = {
            let mut image = Vec::new();
            vector::assign_copy(&mut image, &bytes[first..first + member.size])?;
            decode(&image, file, error)?
        };
        if !decoded {
            return Ok(false);
        }
        for s in 1..file.symbols.len() {
            let symbol = &file.symbols[s];
            if symbol.binding != Binding::Local && symbol.section != kUndefinedSection {
                let bytes = CStr::from_bytes_until_nul(&file.strings[symbol.name as usize..])
                    .unwrap()
                    .to_bytes();
                index.emplace_copy(bytes, || {
                    Ok::<_, StringError>((ByteString::from_bytes(bytes)?, i))
                })?;
            }
        }
    }
    let mut defined = OrderedMap::<ByteString, ()>::new();
    let mut wanted = Vec::new();
    for file in objects.iter() {
        collect(file, &mut defined, &mut wanted)?;
    }
    if defined
        .find_ref_by(|name| name.as_bytes().cmp(b"_start"))
        .is_none()
    {
        vector::emplace_string_bytes(&mut wanted, b"main")?;
    }
    let mut i = 0;
    while i < wanted.len() {
        if defined.find_ref(&wanted[i]).is_some() {
            i += 1;
            continue;
        }
        let Some(member) = index.find(&wanted[i]) else {
            i += 1;
            continue;
        };
        let file = &mut candidates[member];
        collect(file, &mut defined, &mut wanted)?;
        vector::push_with(objects, || {
            Ok::<_, BadAlloc>(ObjectFile::move_construct(file))
        })?;
        i += 1;
    }
    Ok(true)
}
