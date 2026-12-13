//! Translation of dev/src/asm/registers.cpp.
use super::asm_model_h::{Register, RegisterBank};
use crate::compat::byte_string::{ByteString, StringError};
const kGpr: [[&[u8]; 4]; 16] = [
    [b"al", b"ax", b"eax", b"rax"],
    [b"cl", b"cx", b"ecx", b"rcx"],
    [b"dl", b"dx", b"edx", b"rdx"],
    [b"bl", b"bx", b"ebx", b"rbx"],
    [b"spl", b"sp", b"esp", b"rsp"],
    [b"bpl", b"bp", b"ebp", b"rbp"],
    [b"sil", b"si", b"esi", b"rsi"],
    [b"dil", b"di", b"edi", b"rdi"],
    [b"r8b", b"r8w", b"r8d", b"r8"],
    [b"r9b", b"r9w", b"r9d", b"r9"],
    [b"r10b", b"r10w", b"r10d", b"r10"],
    [b"r11b", b"r11w", b"r11d", b"r11"],
    [b"r12b", b"r12w", b"r12d", b"r12"],
    [b"r13b", b"r13w", b"r13d", b"r13"],
    [b"r14b", b"r14w", b"r14d", b"r14"],
    [b"r15b", b"r15w", b"r15d", b"r15"],
];
const kHigh: [&[u8]; 4] = [b"ah", b"ch", b"dh", b"bh"];
const kSegment: [&[u8]; 6] = [b"es", b"cs", b"ss", b"ds", b"fs", b"gs"];
struct Family {
    prefix: &'static [u8],
    bank: RegisterBank,
    count: u32,
    bits: u32,
}
const kFamilies: [Family; 9] = [
    Family {
        prefix: b"xmm",
        bank: RegisterBank::Vector,
        count: 32,
        bits: 128,
    },
    Family {
        prefix: b"ymm",
        bank: RegisterBank::Vector,
        count: 32,
        bits: 256,
    },
    Family {
        prefix: b"zmm",
        bank: RegisterBank::Vector,
        count: 32,
        bits: 512,
    },
    Family {
        prefix: b"mm",
        bank: RegisterBank::Mmx,
        count: 8,
        bits: 64,
    },
    Family {
        prefix: b"k",
        bank: RegisterBank::Mask,
        count: 8,
        bits: 64,
    },
    Family {
        prefix: b"tmm",
        bank: RegisterBank::Tile,
        count: 8,
        bits: 8192,
    },
    Family {
        prefix: b"cr",
        bank: RegisterBank::Control,
        count: 16,
        bits: 64,
    },
    Family {
        prefix: b"dr",
        bank: RegisterBank::Debug,
        count: 16,
        bits: 64,
    },
    Family {
        prefix: b"db",
        bank: RegisterBank::Debug,
        count: 8,
        bits: 64,
    },
];
fn number(text: &[u8], value: &mut u32) -> bool {
    if text[0] == 0 || (text[0] == b'0' && text[1] != 0) {
        return false;
    }
    *value = 0;
    for &c in text {
        if c == 0 {
            break;
        }
        if !c.is_ascii_digit() || *value >= 32 {
            return false;
        }
        *value = *value * 10 + (c - b'0') as u32;
    }
    *value < 32
}
fn view(bank: RegisterBank, number: u32, bits: u32, offset: u32) -> Register {
    Register {
        bank,
        number: number as u8,
        bits: bits as u16,
        offset: offset as u8,
    }
}
pub fn parse_aarch64_register(name: &[u8], size: usize, reg: &mut Register) -> bool {
    if size == 2 {
        if &name[..2] == b"sp" {
            *reg = view(RegisterBank::Gpr, 31, 64, 0);
            return true;
        }
        if &name[..2] == b"lr" || &name[..2] == b"fp" {
            *reg = view(
                RegisterBank::Gpr,
                if name[0] == b'l' { 30 } else { 29 },
                64,
                0,
            );
            return true;
        }
    }
    if !(2..=3).contains(&size) {
        return false;
    }
    let mut digits = [0; 3];
    digits[..size - 1].copy_from_slice(&name[1..size]);
    let mut n = 0;
    if !number(&digits, &mut n) {
        return false;
    }
    if matches!(name[0], b'x' | b'w' | b'r') {
        if n > 30 {
            return false;
        }
        *reg = view(
            RegisterBank::Gpr,
            n,
            if name[0] == b'w' { 32 } else { 64 },
            0,
        );
        return true;
    }
    if matches!(name[0], b'v' | b'q' | b'd' | b's' | b'h' | b'b') {
        *reg = view(RegisterBank::Vector, n, 128, 0);
        return true;
    }
    false
}

pub fn parse_register(mut name: &[u8], mut size: usize, reg: &mut Register) -> bool {
    if size != 0 && name[0] == b'%' {
        name = &name[1..];
        size -= 1;
    }
    if size == 0 || size >= 9 {
        return false;
    }
    let mut text = [0u8; 9];
    for i in 0..size {
        if name[i] == 0 {
            return false;
        }
        text[i] = if name[i] >= b'A' && name[i] <= b'Z' {
            name[i] + (b'a' - b'A')
        } else {
            name[i]
        };
    }
    text[size] = 0;
    for (i, register_names) in kGpr.iter().enumerate() {
        for (width, &register_name) in register_names.iter().enumerate() {
            if &text[..size] == register_name {
                *reg = view(RegisterBank::Gpr, i as u32, 8u32 << width, 0);
                return true;
            }
        }
    }
    for (i, high_name) in kHigh.iter().enumerate() {
        if &text[..size] == *high_name {
            *reg = view(RegisterBank::Gpr, i as u32, 8, 8);
            return true;
        }
    }
    for (i, segment_name) in kSegment.iter().enumerate() {
        if &text[..size] == *segment_name {
            *reg = view(RegisterBank::Segment, i as u32, 16, 0);
            return true;
        }
    }
    for family in &kFamilies {
        let prefix = family.prefix.len();
        let mut n = 0;
        if size > prefix
            && &text[..prefix] == family.prefix
            && number(&text[prefix..], &mut n)
            && n < family.count
        {
            *reg = view(family.bank, n, family.bits, 0);
            return true;
        }
    }
    if text[0] == b'r' && text[1] >= b'1' && text[1] <= b'3' {
        let mut bits = 64;
        let mut n = 0;
        let last = text[size - 1];
        if last == b'b' || last == b'w' || last == b'd' {
            bits = if last == b'b' {
                8
            } else if last == b'w' {
                16
            } else {
                32
            };
            text[size - 1] = 0;
        }
        if number(&text[1..], &mut n) && n >= 16 {
            *reg = view(RegisterBank::Gpr, n, bits, 0);
            return true;
        }
    }
    if &text[..size] == b"st" {
        *reg = view(RegisterBank::X87, 0, 80, 0);
        return true;
    }
    if (size == 3 && text[0] == b's' && text[1] == b't' && text[2] >= b'0' && text[2] <= b'7')
        || (size == 5
            && text[0] == b's'
            && text[1] == b't'
            && text[2] == b'('
            && text[3] >= b'0'
            && text[3] <= b'7'
            && text[4] == b')')
    {
        *reg = view(
            RegisterBank::X87,
            (text[if size == 3 { 2 } else { 3 }] - b'0') as u32,
            80,
            0,
        );
        return true;
    }
    false
}
pub fn register_name(reg: &Register) -> Result<ByteString, StringError> {
    if reg.bank == RegisterBank::Gpr && reg.number < 32 {
        if reg.bits == 8 && reg.offset == 8 && reg.number < 4 {
            return ByteString::from_bytes(kHigh[reg.number as usize]);
        }
        let width = if reg.bits == 8 {
            0
        } else if reg.bits == 16 {
            1
        } else if reg.bits == 32 {
            2
        } else {
            3
        };
        if reg.offset != 0 || (8u32 << width) != reg.bits as u32 {
            return Ok(ByteString::new());
        }
        if reg.number < 16 {
            return ByteString::from_bytes(kGpr[reg.number as usize][width]);
        }
        let mut out = ByteString::from_bytes(b"r")?;
        let mut digits = [0; 20];
        out.append(crate::compat::host_metrics::decimal_long(
            reg.number as i64,
            &mut digits,
        ))?;
        out.append(if width == 0 {
            b"b"
        } else if width == 1 {
            b"w"
        } else if width == 2 {
            b"d"
        } else {
            b""
        })?;
        return Ok(out);
    }
    if reg.offset != 0 {
        return Ok(ByteString::new());
    }
    if reg.bank == RegisterBank::Segment && reg.bits == 16 && reg.number < 6 {
        return ByteString::from_bytes(kSegment[reg.number as usize]);
    }
    if reg.bank == RegisterBank::Mask
        && reg.number < 8
        && (reg.bits == 8 || reg.bits == 16 || reg.bits == 32 || reg.bits == 64)
    {
        let mut out = ByteString::from_bytes(b"k")?;
        let mut digits = [0; 20];
        out.append(crate::compat::host_metrics::decimal_long(
            reg.number as i64,
            &mut digits,
        ))?;
        return Ok(out);
    }
    if reg.bank == RegisterBank::X87 && reg.bits == 80 && reg.number < 8 {
        let mut out = ByteString::from_bytes(b"st(")?;
        let mut digits = [0; 20];
        out.append(crate::compat::host_metrics::decimal_long(
            reg.number as i64,
            &mut digits,
        ))?;
        out.push_back(b')')?;
        return Ok(out);
    }
    for family in &kFamilies {
        if reg.bank == family.bank
            && reg.bits as u32 == family.bits
            && (reg.number as u32) < family.count
        {
            let mut out = ByteString::from_bytes(family.prefix)?;
            let mut digits = [0; 20];
            out.append(crate::compat::host_metrics::decimal_long(
                reg.number as i64,
                &mut digits,
            ))?;
            return Ok(out);
        }
    }
    Ok(ByteString::new())
}
