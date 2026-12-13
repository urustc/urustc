//! Translation of dev/src/aarch64/link.cpp.
use super::aarch64_link_h::*;
use super::elf_format_h::get_le;
use crate::compat::{
    byte_string::{ByteString, StringError},
    decimal,
};

pub fn apply_relocation(
    r#type: u32,
    field: &mut [u8],
    room: u64,
    mut value: u64,
    place: u64,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    if r#type == 0 {
        return Ok(true);
    }
    let bytes = if r#type == Abs64 || r#type == Prel64 {
        8
    } else {
        4
    };
    if room < bytes as u64 {
        error.assign(b"AArch64 relocation exceeds its section")?;
        return Ok(false);
    }
    let delta = value.wrapping_sub(place) as i64;
    let mut word = get_le(field, bytes);
    let mut fits = true;
    match r#type {
        Abs64 => word = value,
        Abs32 => {
            fits = value <= u32::MAX as u64;
            word = value;
        }
        Prel64 => word = delta as u64,
        Prel32 => {
            fits = delta >= i32::MIN as i64 && delta <= i32::MAX as i64;
            word = delta as u64;
        }
        MovwUabsG0 | MovwUabsG0Nc | MovwUabsG1 | MovwUabsG1Nc | MovwUabsG2 | MovwUabsG2Nc
        | MovwUabsG3 | MovwSabsG0 | MovwSabsG1 | MovwSabsG2 => {
            let shift = wide_move_chunk(r#type) * 16;
            if r#type >= MovwSabsG0 {
                let signed_value = value as i64;
                let limit = 1i64 << (shift + 16);
                fits = signed_value >= -limit && signed_value < limit;
                if signed_value < 0 {
                    word &= (!(1u32 << 30)) as u64; // MOVN
                    value = !value;
                } else {
                    word |= 1u64 << 30; // MOVZ
                }
            } else if r#type != MovwUabsG3 && (r#type - MovwUabsG0).is_multiple_of(2) {
                fits = (value >> (shift + 16)) == 0;
            }
            word = (word & (!(0xffffu32 << 5)) as u64) | (((value >> shift) & 0xffff) << 5);
        }
        Jump26 | Call26 => {
            fits = (delta & 3) == 0 && (-(1i64 << 27)..(1i64 << 27)).contains(&delta);
            word = (word & 0xfc000000) | (((delta as u64) >> 2) & 0x03ffffff);
        }
        TestBranch14 | CondBranch19 | LdPrelLo19 => {
            let bits = if r#type == TestBranch14 { 14 } else { 19 };
            let limit = 1i64 << (bits + 1);
            let mask = (1u32 << bits) - 1;
            fits = (delta & 3) == 0 && delta >= -limit && delta < limit;
            word = (word & (!(mask << 5)) as u64) | ((((delta as u64) >> 2) & mask as u64) << 5);
        }
        AdrPrelLo21 | AdrPrelPage21 | GotPage => {
            let offset = if r#type == AdrPrelLo21 {
                delta
            } else {
                ((value >> 12) as i64) - ((place >> 12) as i64)
            };
            fits = (-(1i64 << 20)..(1i64 << 20)).contains(&offset);
            word = (word & (!0x60ffffe0u32) as u64)
                | (((offset as u64) & 3) << 29)
                | ((((offset as u64) >> 2) & 0x7ffff) << 5);
        }
        AddLo12 | Ldst8Lo12 | Ldst16Lo12 | Ldst32Lo12 | Ldst64Lo12 | GotLo12 | Ldst128Lo12 => {
            let scale = match r#type {
                Ldst16Lo12 => 1,
                Ldst32Lo12 => 2,
                Ldst64Lo12 | GotLo12 => 3,
                Ldst128Lo12 => 4,
                _ => 0,
            };
            fits = (value & ((1u64 << scale) - 1)) == 0;
            word = (word & (!(0xfffu32 << 10)) as u64) | (((value & 4095) >> scale) << 10);
        }
        _ => {
            let mut message = decimal::unsigned(r#type as u64)?;
            message.insert_prefix(b"unsupported AArch64 relocation ")?;
            error.move_assign(message);
            return Ok(false);
        }
    }
    if !fits {
        let mut message = decimal::unsigned(r#type as u64)?;
        message.insert_prefix(b"misaligned or out-of-range AArch64 relocation ")?;
        error.move_assign(message);
        return Ok(false);
    }
    for (i, field_byte) in field[..bytes as usize].iter_mut().enumerate() {
        *field_byte = (word >> (i * 8)) as u8;
    }
    Ok(true)
}
