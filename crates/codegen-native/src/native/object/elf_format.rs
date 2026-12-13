//! Translation of dev/src/native/object/elf_format.h.
use crate::compat::{BadAlloc, vector};

pub const kElfHeaderBytes: u32 = 64;
pub const kSectionHeaderBytes: u32 = 64;
pub const kProgramHeaderBytes: u32 = 56;
pub const kSymbolBytes: u32 = 24;
pub const kRelaBytes: u32 = 24;
pub const kEtRel: u16 = 1;
pub const kEtExec: u16 = 2;
pub const kEm386: u16 = 3;
pub const kEmX86_64: u16 = 62;
pub const kEmAArch64: u16 = 183;
pub const kShtProgbits: u32 = 1;
pub const kShtSymtab: u32 = 2;
pub const kShtStrtab: u32 = 3;
pub const kShtRela: u32 = 4;
pub const kShtNote: u32 = 7;
pub const kShtNobits: u32 = 8;
pub const kShtRel: u32 = 9;
pub const kShtInitArray: u32 = 14;
pub const kShtFiniArray: u32 = 15;
pub const kShtPreinitArray: u32 = 16;
pub const kShtGroup: u32 = 17;
pub const kShtSymtabShndx: u32 = 18;
pub const kShfWrite: u64 = 0x1;
pub const kShfAlloc: u64 = 0x2;
pub const kShfExecinstr: u64 = 0x4;
pub const kShfMerge: u64 = 0x10;
pub const kShfStrings: u64 = 0x20;
pub const kShfInfoLink: u64 = 0x40;
pub const kShfGroup: u64 = 0x200;
pub const kShfTls: u64 = 0x400;
pub const kShnLoreserve: u32 = 0xff00;
pub const kShnAbs: u32 = 0xfff1;
pub const kShnCommon: u32 = 0xfff2;
pub const kShnXindex: u32 = 0xffff;
pub const kGrpComdat: u32 = 1;
pub const kStbLocal: u8 = 0;
pub const kStbGlobal: u8 = 1;
pub const kStbWeak: u8 = 2;
pub const kStbGnuUnique: u8 = 10;
pub const kSttNotype: u8 = 0;
pub const kSttObject: u8 = 1;
pub const kSttFunc: u8 = 2;
pub const kSttSection: u8 = 3;
pub const kSttFile: u8 = 4;
pub const kSttCommon: u8 = 5;
pub const kSttTls: u8 = 6;
pub const kSttGnuIfunc: u8 = 10;

pub fn put16(out: &mut Vec<u8>, value: u64) -> Result<(), BadAlloc> {
    vector::push(out, value as u8)?;
    vector::push(out, (value >> 8) as u8)?;
    Ok(())
}

pub fn put32(out: &mut Vec<u8>, value: u64) -> Result<(), BadAlloc> {
    for k in 0..4 {
        vector::push(out, (value >> (8 * k)) as u8)?;
    }
    Ok(())
}

pub fn put64(out: &mut Vec<u8>, value: u64) -> Result<(), BadAlloc> {
    for k in 0..8 {
        vector::push(out, (value >> (8 * k)) as u8)?;
    }
    Ok(())
}

pub fn put_elf_ident(out: &mut Vec<u8>, elf_class: u8) -> Result<(), BadAlloc> {
    let ident = [
        0x7f, b'E', b'L', b'F', elf_class, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    vector::insert_copy(out, &ident)
}

pub fn get_le(bytes: &[u8], count: u32) -> u64 {
    let mut value = 0;
    for k in 0..count {
        value |= (bytes[k as usize] as u64) << (8 * k);
    }
    value
}
