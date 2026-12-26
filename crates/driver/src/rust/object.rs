//! A program's object, and what the driver reads and changes of one: the
//! symbols it defines, for a library's index, and its personality.
//!
//! The backend writes GCC-compatible unwind tables that name the host's
//! C++ personality; Rust's landing pads run under std's
//! `rust_eh_personality`, the `eh_personality` language item.

use std::ops::Range;

use urc_codegen_native::native_program::{
    Placement, SectionOptions, compile_placed_members, validate,
};
use urc_codegen_wasm::command;
use urc_common::compat::threads::Threads;
use urc_common::target_model_h::Target;
use urc_frontend_rust::configuration::Platform;
use urc_frontend_rust::metadata::extent::{MODULE, OBJECT, SECTION, write_number};
use urc_lowir::lowir_program_h::Program;

/// How a program's object is compiled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code {
    /// The optimization level, 0 to 3.
    pub level: u32,
    /// Whether each symbol has a section of its own.
    pub sections: bool,
    pub placement: Placement,
    /// The threads that may work on it, which leave no trace in it.
    pub threads: Threads,
}

/// Compiles `program` as `code` says. `Err` says why it cannot.
pub fn compile(program: Program, code: Code) -> Result<Vec<u8>, String> {
    compile_members(program, code, None)
}

pub fn compile_members(
    program: Program,
    code: Code,
    members: Option<&mut Vec<Vec<u8>>>,
) -> Result<Vec<u8>, String> {
    let sections = SectionOptions {
        function_sections: code.sections,
        data_sections: code.sections,
    };
    super::inspect::write_program(&program)?;
    if program.target == Target::Wasi {
        return module(program, code.level)
            .map_err(|why| format!("cannot compile the program's object: {why}"));
    }
    compile_placed_members(
        program,
        code.level,
        code.placement,
        sections,
        code.threads,
        members,
    )
    .map_err(|why| format!("cannot compile the program's object: {why}"))
}

/// [`compile`] for WebAssembly, where every symbol is on its own.
fn module(mut program: Program, level: u32) -> Result<Vec<u8>, String> {
    match validate(&mut program) {
        Ok(None) => command::compile(program, level),
        Ok(Some(wrong)) => Err(String::from_utf8_lossy(wrong.as_bytes()).into_owned()),
        Err(error) => Err(format!("{:?}", error.into_kind())),
    }
}

const HOST: &[u8] = b"__gxx_personality_v0\0";
/// The same length, so every string and offset stays.
const RUST: &[u8] = b"rust_eh_personality\0\0";

/// Names `rust_eh_personality` wherever the ELF `object`'s symbol names
/// say the host's personality, the reference `DW.ref.` cell's included.
/// Other objects of the link keep their own.
pub fn bind_personality(object: &mut [u8]) {
    let Some((_, names)) = Elf(object).symbols() else {
        return;
    };
    let names = &mut object[names];
    let mut at = 0;
    while let Some(found) = (names[at..].windows(HOST.len())).position(|bytes| bytes == HOST) {
        at += found;
        names[at..at + RUST.len()].copy_from_slice(RUST);
    }
}

/// What precedes and follows `metadata` in an object whose one section
/// holds it, which a reader finds by its name
/// ([`urc_frontend_rust::metadata::extent`]). A linker drops the section, or with
/// `kept` leaves it in its output unread by the program.
pub fn around(platform: Platform, metadata: &[u8], kept: bool) -> (Vec<u8>, Vec<u8>) {
    const HEADER: usize = 64;
    const PROGBITS: u32 = 1;
    const STRTAB: u32 = 3;
    const EXCLUDE: u64 = 1 << 31;
    const RETAIN: u64 = 1 << 21;
    const GNU: u8 = 3;
    let machine: u16 = match platform {
        Platform::X86_64Linux => 62,
        Platform::AArch64Linux => 183,
        Platform::Wasm32Wasi => return (module_before(metadata.len()), Vec::new()),
    };
    let mut names = vec![0];
    names.extend_from_slice(SECTION.as_bytes());
    names.push(0);
    let strings = names.len();
    names.extend_from_slice(b".shstrtab\0");
    let at = HEADER + metadata.len();
    let table = (at + names.len()).next_multiple_of(8);
    let mut out = Vec::with_capacity(HEADER);
    out.extend_from_slice(OBJECT);
    // The version, the ABI and no padding. The flag that keeps a section is
    // an extension of the GNU ABI, and GNU ld heeds it in such an object
    // alone.
    out.extend_from_slice(&[1, if kept { GNU } else { 0 }, 0, 0, 0, 0, 0, 0, 0, 0]);
    // A relocatable object without an entry or segments.
    for half in [1, machine, 1, 0] {
        out.extend_from_slice(&half.to_le_bytes());
    }
    for word in [0, 0, table as u64] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for half in [0, 0, HEADER as u16, 0, 0, HEADER as u16, 3, 2] {
        out.extend_from_slice(&half.to_le_bytes());
    }
    let mut after = names;
    let length = after.len();
    // The first record names no section.
    after.resize(table + HEADER - at, 0);
    let flags = if kept { RETAIN } else { EXCLUDE };
    let records = [
        (1, PROGBITS, flags, HEADER, metadata.len()),
        (strings as u32, STRTAB, 0, at, length),
    ];
    for (name, kind, flags, at, len) in records {
        after.extend_from_slice(&name.to_le_bytes());
        after.extend_from_slice(&kind.to_le_bytes());
        for word in [flags, 0, at as u64, len as u64, 0, 1, 0] {
            after.extend_from_slice(&word.to_le_bytes());
        }
    }
    (out, after)
}

/// What precedes `length` bytes of metadata in a relocatable WebAssembly
/// module whose last section holds them: a linker takes a module only with a
/// section `linking`, here one that lists nothing.
fn module_before(length: usize) -> Vec<u8> {
    const LINKING: &[u8] = b"linking\x02";
    let mut out = MODULE.to_vec();
    out.extend_from_slice(&[0, LINKING.len() as u8 + 1, LINKING.len() as u8 - 1]);
    out.extend_from_slice(LINKING);
    out.push(0);
    write_number(&mut out, (1 + SECTION.len() + length) as u32);
    out.push(SECTION.len() as u8);
    out.extend_from_slice(SECTION.as_bytes());
    out
}

/// The names of the symbols `object` defines for others.
pub fn definitions(object: &[u8]) -> Vec<&[u8]> {
    const SYMBOL: usize = 24;
    let elf = Elf(object);
    let Some((symbols, names)) = elf.symbols() else {
        return Vec::new();
    };
    let names = &object[names];
    let mut found = Vec::new();
    for symbol in object[symbols].as_chunks::<SYMBOL>().0 {
        let (binding, section) = (symbol[4] >> 4, (symbol[6], symbol[7]));
        let global = matches!(binding, 1 | 2) && section != (0, 0);
        let at = u32::from_le_bytes([symbol[0], symbol[1], symbol[2], symbol[3]]) as usize;
        if let Some(name) = names.get(at..).filter(|_| global) {
            let end = name.iter().position(|&byte| byte == 0);
            found.push(&name[..end.unwrap_or(name.len())]);
        }
    }
    found
}

/// A little-endian ELF64 object.
struct Elf<'o>(&'o [u8]);

impl Elf<'_> {
    fn word(&self, at: usize, len: usize) -> Option<usize> {
        let mut bytes = [0; 8];
        bytes[..len].copy_from_slice(self.0.get(at..at + len)?);
        usize::try_from(u64::from_le_bytes(bytes)).ok()
    }

    /// The bytes of the symbol table and of the strings it names its
    /// symbols from.
    fn symbols(&self) -> Option<(Range<usize>, Range<usize>)> {
        const SYMTAB: usize = 2;
        if self.0.get(..OBJECT.len())? != OBJECT {
            return None;
        }
        let table = self.word(0x28, 8)?;
        let (size, count) = (self.word(0x3a, 2)?, self.word(0x3c, 2)?);
        // More sections than the header counts: the first one's size.
        let count = match count {
            0 => self.word(table + 0x20, 8)?,
            count => count,
        };
        let section = |index: usize| table + index * size;
        let bytes = |at: usize| -> Option<Range<usize>> {
            let (start, length) = (self.word(at + 0x18, 8)?, self.word(at + 0x20, 8)?);
            let range = start..start.checked_add(length)?;
            self.0.get(range.clone()).map(|_| range)
        };
        let kind = |index: usize| self.word(section(index) + 4, 4);
        let symbols = section((0..count).find(|&index| kind(index) == Some(SYMTAB))?);
        let names = section(self.word(symbols + 0x28, 4)?);
        Some((bytes(symbols)?, bytes(names)?))
    }
}

#[cfg(test)]
mod tests {
    use super::{HOST, Platform, RUST, around, bind_personality, definitions};
    use urc_frontend_rust::metadata::extent::Extent;

    #[test]
    fn metadata_is_found_in_every_platforms_object() {
        // Long enough that its length takes several bytes.
        let metadata: Vec<u8> = (0..70_000u32).map(|at| at as u8).collect();
        for platform in Platform::ALL {
            let (before, after) = around(platform, &metadata, true);
            let name = format!("urustc-object-{}-{}", platform.name(), std::process::id());
            let path = std::env::temp_dir().join(name);
            std::fs::write(&path, [&before[..], &metadata, &after].concat()).unwrap();
            let found = Extent::open(&path).and_then(|extent| extent.whole());
            // One without its last byte is no object.
            std::fs::write(&path, [&before[..], &metadata[1..]].concat()).unwrap();
            let short = Extent::open(&path).map(drop);
            std::fs::remove_file(&path).unwrap();
            assert!(found == Ok(metadata.clone()), "{}", platform.name());
            assert!(short.is_err(), "{}", platform.name());
        }
    }

    #[test]
    fn the_names_keep_their_length() {
        assert_eq!(HOST.len(), RUST.len());
        let mut other = b"no object".to_vec();
        bind_personality(&mut other);
        assert_eq!(other, b"no object");
        assert!(definitions(&other).is_empty());
    }
}
