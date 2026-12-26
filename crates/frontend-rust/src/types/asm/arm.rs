//! AArch64's inline assembly registers (rustc's `AArch64InlineAsmReg`):
//! `reg` is a general register, `vreg` a vector register, `vreg_low16` one
//! of the first sixteen, and `preg` a predicate register or `ffr`, which
//! only a clobber names. A general register is its number as an
//! [`AsmReg::Explicit`] family, whichever of its names is used.

use super::{AsmReg, Held, RegClass, Units, numbered};

pub(super) const CLASSES: [(&str, RegClass); 4] = [
    ("reg", RegClass::Reg),
    ("vreg", RegClass::Vreg),
    ("vreg_low16", RegClass::VregLow16),
    ("preg", RegClass::Preg),
];

/// `ffr`'s number among the predicate registers.
const FFR: u8 = 16;

/// The register `name` names. The stack pointer, the frame pointer, the
/// zero register and `x19` (LLVM's own) are no operands.
pub(super) fn register(name: &str) -> Option<AsmReg> {
    let general = |family| AsmReg::Explicit { family, bits: 64 };
    let fixed = |class| move |number| AsmReg::Fixed { class, number };
    match name {
        "lr" | "wlr" => return Some(general(30)),
        "ffr" => return Some(fixed(RegClass::Preg)(FFR)),
        _ => {}
    }
    let (prefix, _) = name.split_at_checked(1)?;
    match prefix {
        "x" | "w" => numbered(name, prefix, 31)
            .filter(|number| !matches!(number, 19 | 29))
            .map(general),
        "v" | "b" | "h" | "s" | "d" | "q" | "z" => {
            numbered(name, prefix, 32).map(fixed(RegClass::Vreg))
        }
        "p" => numbered(name, prefix, 16).map(fixed(RegClass::Preg)),
        _ => None,
    }
}

/// The units of register `reg`.
pub(super) fn units(reg: AsmReg) -> Option<Units> {
    let (unit, class) = match reg {
        AsmReg::Explicit { family, .. } => (u16::from(family), RegClass::Reg),
        AsmReg::Fixed { class, number } => {
            let base = match class {
                RegClass::Preg => 0x200,
                _ => 0x100,
            };
            (base + u16::from(number), class)
        }
        _ => return None,
    };
    Some(Units {
        unit,
        parts: 1,
        needs: 0,
        class,
    })
}

/// The modifiers class `class` takes.
pub(super) fn modifiers(class: RegClass) -> &'static [u8] {
    match class {
        RegClass::Reg => b"wx",
        RegClass::Vreg | RegClass::VregLow16 => b"bhsdqv",
        _ => b"",
    }
}

/// Whether a register of class `class` can hold `held`.
pub(super) fn holds(class: RegClass, held: Held) -> bool {
    match (class, held) {
        (_, Held::Pointer | Held::Function) => class != RegClass::Preg,
        (RegClass::Reg, Held::Int(bits) | Held::Float(bits)) => bits <= 64,
        (RegClass::Vreg | RegClass::VregLow16, Held::Int(bits)) => bits <= 64,
        (RegClass::Vreg | RegClass::VregLow16, Held::Float(_)) => true,
        (RegClass::Vreg | RegClass::VregLow16, Held::Vector(bits)) => matches!(bits, 64 | 128),
        _ => false,
    }
}
