#![forbid(unsafe_code)]
//! Translation of dev/src/sema/placeholder_words.h.
//! A structural key starts with three scope/type words, followed by tagged
//! operands in prefix order. Pointer words retain their original identities.

pub const kWordNode: u64 = 1;
pub const kWordName: u64 = 2;
pub const kWordFreeName: u64 = 3;
pub const kWordEntity: u64 = 4;
pub const kWordParameter: u64 = 5;
pub const kWordType: u64 = 6;
pub const kWordArguments: u64 = 7;
pub const kWordLiteral: u64 = 8;
pub const kWordThis: u64 = 9;
pub const kWordAbsent: u64 = 10;
pub const kWordConstant: u64 = 11;
pub const kWordFunction: u64 = 12;

pub const kPlaceholderKeyPrefix: u32 = 3;

pub fn Word(tag: u64, value: u64) -> u64 {
    tag | value << 8
}

pub fn WordTag(word: u64) -> u64 {
    word & 0xff
}

pub fn WordValue(word: u64) -> u64 {
    word >> 8
}

pub fn ParameterWord(index: u64, level: u64) -> u64 {
    Word(kWordParameter, index | level << 24)
}

pub fn ParameterIndex(word: u64) -> u32 {
    (WordValue(word) & 0xffffff) as u32
}

pub fn ParameterLevel(word: u64) -> u32 {
    (WordValue(word) >> 24) as u32
}
