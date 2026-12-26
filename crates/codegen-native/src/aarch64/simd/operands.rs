//! The operands of floating-point and SIMD instructions as they are written.

use super::super::{
    aarch64_assembler_cpp::condition_code,
    asm_model_h::{Register, RegisterBank},
    asm_registers_cpp::parse_aarch64_register,
    assembly_module_expression_h::{ExpressionSymbols, assembly_module_expression},
    assembly_module_text_h::{ModuleCursor, ModuleError},
    assembly_parser_h::SymbolLookup,
};
use crate::compat::{byte_string::ByteString, vector};

/// A scalar register such as `s0`, or a vector register with its
/// arrangement such as `v0.4s`. The size is the logarithm of an element's
/// bytes. `v0.s` has no lanes: it is part of a lane's name.
#[derive(Clone, Copy)]
pub(super) struct Vector {
    pub number: u32,
    pub size: u32,
    pub lanes: u32,
    pub scalar: bool,
}

/// `v0.s[1]`, `v0.4b[1]` for one of the groups of four bytes, or `v0[1]`,
/// a group of one.
#[derive(Clone, Copy)]
pub(super) struct Lane {
    pub number: u32,
    pub size: u32,
    pub group: u32,
    pub index: u32,
}

/// `{v0.4s, v1.4s}`, or `{v0.s, v1.s}[1]`.
#[derive(Clone, Copy)]
pub(super) struct List {
    pub of: Vector,
    pub count: u32,
    pub index: Option<u32>,
}

#[derive(Clone, Copy)]
pub(super) struct General {
    pub number: u32,
    pub wide: bool,
    pub stack: bool,
}

/// `[x0]`, and what is added to the register after the access.
#[derive(Clone, Copy)]
pub(super) struct Address {
    pub base: u32,
    pub after: Option<After>,
}

#[derive(Clone, Copy)]
pub(super) enum After {
    Bytes(u64),
    Register(u32),
}

#[derive(Clone, Copy)]
pub(super) enum Operand {
    Vector(Vector),
    Lane(Lane),
    List(List),
    General(General),
    Address(Address),
    Immediate(u64),
    Float(f64),
    /// `lsl #8`, or `msl #8`, which shifts ones in.
    Shift {
        ones: bool,
        count: u32,
    },
    Condition(u32),
}

impl Operand {
    pub(super) fn is_half(&self) -> bool {
        matches!(self, Operand::Vector(of) if of.size == 1)
    }
}

impl General {
    /// Whether this is the width that elements of `size` move to and from.
    pub(super) fn holds(self, size: u32) -> bool {
        self.wide == (size == 3) && !self.stack
    }
}

impl Vector {
    pub(super) fn bytes(self) -> u32 {
        self.lanes << self.size
    }

    /// Whether the lanes fill a whole register or its lower half.
    pub(super) fn fills(self) -> bool {
        self.scalar || matches!(self.bytes(), 8 | 16)
    }

    pub(super) fn wide(self) -> bool {
        !self.scalar && self.bytes() == 16
    }

    /// The bit for sixteen bytes.
    pub(super) fn quad(self) -> u32 {
        u32::from(self.wide()) << 30
    }

    pub(super) fn like(self, other: Vector) -> bool {
        (self.size, self.lanes, self.scalar) == (other.size, other.lanes, other.scalar)
    }

    /// Whether the elements are twice as wide as those of `narrow`, which is
    /// a scalar too or has them in one half of its register.
    pub(super) fn is_twice(self, narrow: Vector) -> bool {
        self.size == narrow.size + 1
            && self.scalar == narrow.scalar
            && (self.scalar || self.wide() && narrow.fills())
    }

    /// Whether this is written as `shape`, such as `s` or `4s`.
    pub(super) fn is(self, shape: &str) -> bool {
        let (count, letter) = shape.split_at(shape.len() - 1);
        let size = b"bhsdq".iter().position(|&of| letter.as_bytes() == [of]);
        size == Some(self.size as usize)
            && match self.scalar {
                true => count.is_empty(),
                false => count.parse() == Ok(self.lanes),
            }
    }
}

/// The byte that stands for `value`: a sign, three bits of exponent and
/// four of fraction.
pub(super) fn float_byte(value: f64) -> Option<u32> {
    (0..256u32).find(|byte| {
        let exponent = ((byte >> 4 & 7) ^ 4) as i32 - 3;
        let size = f64::from(16 + (byte & 15)) / 16.0 * 2f64.powi(exponent);
        value == if byte >> 7 != 0 { -size } else { size }
    })
}

/// Whether the first operand is a floating-point or vector register, or the
/// second a lane.
pub(super) fn name_vectors(cursor: &ModuleCursor<'_>) -> bool {
    let mut at = 0;
    let blank = |at: &mut u32| {
        while matches!(cursor.current(*at), b' ' | b'\t') {
            *at += 1;
        }
    };
    let digits = |mut at: u32| {
        let first = at;
        while cursor.current(at).is_ascii_digit() {
            at += 1;
        }
        (at > first).then_some(at)
    };
    blank(&mut at);
    if b"vbhsdq".contains(&cursor.current(at)) && cursor.current(at) != 0 {
        let end = digits(at + 1).map(|end| cursor.current(end));
        if matches!(end, Some(0 | b' ' | b'\t' | b',' | b'.')) {
            return true;
        }
    }
    while !matches!(cursor.current(at), 0 | b',') {
        at += 1;
    }
    at += 1;
    blank(&mut at);
    cursor.current(at) == b'v' && digits(at + 1).is_some_and(|end| cursor.current(end) == b'.')
}

pub(super) fn operands(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<Vec<Operand>, ModuleError> {
    let mut operands = Vec::new();
    loop {
        vector::push(&mut operands, operand(cursor, symbols)?)?;
        if !cursor.take(b',') {
            return Ok(operands);
        }
    }
}

fn operand(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<Operand, ModuleError> {
    if cursor.take(b'{') {
        return list(cursor, symbols).map(Operand::List);
    }
    if cursor.take(b'[') {
        return address(cursor, symbols).map(Operand::Address);
    }
    if cursor.take(b'#') || cursor.numeric() {
        return match float(cursor) {
            Some(value) => Ok(Operand::Float(value)),
            None => constant(cursor, symbols).map(Operand::Immediate),
        };
    }
    let name = cursor.word()?;
    if let Some(general) = general(&name, symbols) {
        return Ok(Operand::General(general));
    }
    if let Some(of) = vector(&name, symbols) {
        if !cursor.take(b'[') {
            return match of.lanes {
                0 => Err(cursor.fail_literal(b"expected an index of an AArch64 SIMD lane")),
                _ => Ok(Operand::Vector(of)),
            };
        }
        let index = index(cursor, symbols, of)?;
        return Ok(Operand::Lane(Lane {
            number: of.number,
            size: of.size,
            group: of.lanes,
            index,
        }));
    }
    let name = name.as_bytes();
    if matches!(name, b"lsl" | b"msl") {
        cursor.take(b'#');
        let count = constant(cursor, symbols)?;
        return Ok(Operand::Shift {
            ones: name == b"msl",
            count: count.min(255) as u32,
        });
    }
    match condition_code(name) {
        16.. => Err(cursor.fail_literal(b"expected an AArch64 floating-point or SIMD operand")),
        code => Ok(Operand::Condition(code)),
    }
}

fn general(name: &ByteString, symbols: &dyn SymbolLookup) -> Option<General> {
    let spelling = name.as_bytes();
    if matches!(spelling, b"xzr" | b"wzr" | b"wsp") {
        return Some(General {
            number: 31,
            wide: spelling[0] == b'x',
            stack: spelling == b"wsp",
        });
    }
    let mut reg = Register::default();
    let known = parse_aarch64_register(spelling, spelling.len(), &mut reg)
        || symbols.register_alias(name, &mut reg);
    (known && reg.bank == RegisterBank::Gpr).then(|| General {
        number: u32::from(reg.number),
        wide: reg.bits == 64,
        stack: reg.number == 31,
    })
}

fn vector(name: &ByteString, symbols: &dyn SymbolLookup) -> Option<Vector> {
    let name = name.as_bytes();
    let dot = name.iter().position(|&byte| byte == b'.');
    let base = &name[..dot.unwrap_or(name.len())];
    let mut reg = Register::default();
    let physical = parse_aarch64_register(base, base.len(), &mut reg);
    let known = physical || {
        let base = ByteString::from_bytes(base).ok()?;
        symbols.register_alias(&base, &mut reg)
    };
    if !known || reg.bank != RegisterBank::Vector {
        return None;
    }
    let number = u32::from(reg.number);
    let size_of = |letter: u8| b"bhsdq".iter().position(|&of| of == letter);
    // `v0[1]` counts the parts of the register that the instruction reads.
    if name[0] == b'v' && physical && dot.is_none() {
        return Some(Vector {
            number,
            size: 0,
            lanes: 1,
            scalar: false,
        });
    }
    let Some(dot) = dot else {
        return Some(Vector {
            number,
            size: size_of(name[0]).filter(|_| physical)? as u32,
            lanes: 1,
            scalar: true,
        });
    };
    let (&letter, count) = name[dot + 1..].split_last()?;
    let size = size_of(letter)? as u32;
    let lanes = match count {
        b"" => 0,
        b"1" => 1,
        b"2" => 2,
        b"4" => 4,
        b"8" => 8,
        b"16" => 16,
        _ => return None,
    };
    let group = matches!((lanes, size), (4, 0) | (2, 1));
    let fits = matches!(lanes << size, 0 | 8 | 16) || group;
    (fits && !(physical && name[0] != b'v')).then_some(Vector {
        number,
        size,
        lanes,
        scalar: false,
    })
}

fn constant(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
) -> Result<u64, ModuleError> {
    let value = assembly_module_expression(cursor, symbols)?;
    if value.relocatable() {
        return Err(cursor.fail_literal(b"expected a constant in an AArch64 SIMD instruction"));
    }
    Ok(value.bits)
}

/// A number with a point or an exponent, if there is one.
fn float(cursor: &mut ModuleCursor<'_>) -> Option<f64> {
    cursor.space();
    let mut text = [0; 40];
    let mut size = 0;
    loop {
        let byte = cursor.current(size as u32);
        let sign = size == 0 || matches!(text[size - 1], b'e' | b'E');
        let more = byte.is_ascii_digit()
            || matches!(byte, b'.' | b'e' | b'E')
            || sign && matches!(byte, b'-' | b'+');
        if !more || size == text.len() {
            break;
        }
        text[size] = byte;
        size += 1;
    }
    let text = std::str::from_utf8(&text[..size]).ok()?;
    let value = text
        .contains(['.', 'e', 'E'])
        .then(|| text.parse().ok())??;
    cursor.advance(size as u32);
    Some(value)
}

fn close(cursor: &mut ModuleCursor<'_>, bracket: u8) -> Result<(), ModuleError> {
    if cursor.take(bracket) {
        return Ok(());
    }
    Err(cursor.fail_literal(b"expected a closing bracket in an AArch64 SIMD operand"))
}

/// The rest of `[index]`, for one of the lanes or groups of lanes of `of`.
fn index(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut dyn ExpressionSymbols,
    of: Vector,
) -> Result<u32, ModuleError> {
    cursor.take(b'#');
    let index = constant(cursor, symbols)?;
    close(cursor, b']')?;
    let bytes = of.lanes.max(1) << of.size;
    if of.scalar || bytes > 8 || index >= u64::from(16 / bytes) {
        return Err(cursor.fail_literal(b"AArch64 SIMD lane is out of range"));
    }
    Ok(index as u32)
}

fn list(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<List, ModuleError> {
    let next = |cursor: &mut ModuleCursor<'_>, symbols: &dyn SymbolLookup| {
        let name = cursor.word()?;
        match vector(&name, symbols) {
            Some(of) if !of.scalar => Ok(of),
            _ => Err(cursor.fail_literal(b"expected an AArch64 SIMD register in a list")),
        }
    };
    let of = next(cursor, symbols)?;
    let mut count = 1;
    let range = cursor.take(b'-');
    while range || cursor.take(b',') {
        let last = next(cursor, symbols)?;
        let distance = last.number.wrapping_sub(of.number) & 31;
        if !last.like(of) || !range && distance != count || !(1..4).contains(&distance) {
            return Err(
                cursor.fail_literal(b"AArch64 SIMD list must name up to four registers in a row")
            );
        }
        count = distance + 1;
        if range {
            break;
        }
    }
    close(cursor, b'}')?;
    let index = match cursor.take(b'[') {
        true if of.lanes == 0 => Some(index(cursor, symbols, of)?),
        false if of.lanes != 0 && of.fills() => None,
        _ => return Err(cursor.fail_literal(b"invalid AArch64 SIMD list")),
    };
    Ok(List { of, count, index })
}

fn address(
    cursor: &mut ModuleCursor<'_>,
    symbols: &mut (impl ExpressionSymbols + SymbolLookup),
) -> Result<Address, ModuleError> {
    let base = cursor.word()?;
    let base = general(&base, symbols).filter(|base| base.wide && (base.stack || base.number < 31));
    let Some(base) = base else {
        return Err(cursor.fail_literal(b"invalid AArch64 base register"));
    };
    if cursor.take(b',') {
        cursor.take(b'#');
        if constant(cursor, symbols)? != 0 {
            return Err(cursor.fail_literal(b"AArch64 SIMD structure address takes no offset"));
        }
    }
    close(cursor, b']')?;
    let after = match cursor.take(b',') {
        false => None,
        true if cursor.take(b'#') || cursor.numeric() => {
            Some(After::Bytes(constant(cursor, symbols)?))
        }
        true => {
            let name = cursor.word()?;
            match general(&name, symbols) {
                Some(by) if by.wide && by.number < 31 => Some(After::Register(by.number)),
                _ => return Err(cursor.fail_literal(b"invalid AArch64 post-index register")),
            }
        }
    };
    Ok(Address {
        base: base.number,
        after,
    })
}
