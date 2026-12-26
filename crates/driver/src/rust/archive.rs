//! A library archive (`.rlib`) holds its metadata and one or more objects.
//! The symbol index lets the linker select only the members it needs.

use super::object;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::{ARCHIVE, HEADER, MEMBER};

/// The object's member name.
const OBJECT: &str = "unit.o";

/// The archive of a library's `metadata` and `code`.
pub fn library(platform: Platform, metadata: &[u8], code: &[u8]) -> Vec<u8> {
    with_members(platform, metadata, code, &[])
}

/// Index each definition at the beginning of its own archive member.
pub fn with_members(
    platform: Platform,
    metadata: &[u8],
    code: &[u8],
    members: &[Vec<u8>],
) -> Vec<u8> {
    let objects = std::iter::once(code).chain(members.iter().map(Vec::as_slice));
    let names: Vec<_> = objects.clone().map(object::definitions).collect();
    // An object of its own, as linkers read every member as one.
    let (before, after_it) = object::around(platform, metadata, false);
    let wrapped = before.len() + metadata.len() + after_it.len();
    // The index: how many symbols there are, the archive offset of the
    // member that defines each, and their names.
    let text: usize = names.iter().flatten().map(|name| name.len() + 1).sum();
    let count: usize = names.iter().map(Vec::len).sum();
    let index = 4 + 4 * count + text;
    let after = |at: usize, length: usize| at + HEADER + length + length % 2;
    let end = after(after(ARCHIVE.len(), index), wrapped);
    let mut table = Vec::with_capacity(index);
    table.extend_from_slice(&(count as u32).to_be_bytes());
    let mut offset = end;
    for (bytes, defs) in objects.zip(&names) {
        for _ in defs {
            table.extend_from_slice(&(offset as u32).to_be_bytes());
        }
        offset = after(offset, bytes.len());
    }
    for name in names.iter().flatten() {
        table.extend_from_slice(name);
        table.push(0);
    }
    let mut out = Vec::with_capacity(offset);
    out.extend_from_slice(ARCHIVE);
    member(&mut out, "", &[&table]);
    member(&mut out, MEMBER, &[&before, metadata, &after_it]);
    debug_assert_eq!(out.len(), end);
    member(&mut out, OBJECT, &[code]);
    for (i, bytes) in members.iter().enumerate() {
        member(&mut out, &format!("part{i}.o"), &[bytes]);
    }
    debug_assert_eq!(out.len(), offset);
    out
}

/// Appends member `name`: name, time, owner, group, mode, size and the
/// header's end, then its bytes in `parts`, padded to an even length.
fn member(out: &mut Vec<u8>, name: &str, parts: &[&[u8]]) {
    let length: usize = parts.iter().map(|part| part.len()).sum();
    let header = format!(
        "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
        format!("{name}/"),
        0,
        0,
        0,
        644,
        length
    );
    out.extend_from_slice(header.as_bytes());
    parts.iter().for_each(|part| out.extend_from_slice(part));
    if length % 2 == 1 {
        out.push(b'\n');
    }
}

#[cfg(test)]
mod tests {
    use super::{Platform, library};

    #[test]
    fn members_are_even() {
        let bytes = library(Platform::X86_64Linux, b"xyz", b"");
        // The index has no symbol: its count alone.
        assert_eq!(&bytes[8..10], b"/ ");
        assert_eq!(&bytes[72..82], b"lib.rmeta/");
        // An object, which starts with its header.
        assert_eq!(&bytes[132..136], b"\x7fELF");
        assert_eq!(&bytes[196..199], b"xyz");
        let object = bytes.len() - 60;
        assert_eq!(&bytes[object..object + 7], b"unit.o/");
        assert_eq!(object % 2, 0);
    }
}
