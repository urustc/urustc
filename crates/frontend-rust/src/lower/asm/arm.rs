//! AArch64's inline assembly: an operand's registers and views, the
//! registers of `clobber_abi`, and the extensions a block may use.

use super::super::Lower;
use crate::lowered::{AsmOperand, AsmPiece, AsmRegs, REGISTERS, Ty, XMM};
use crate::names::NONE;
use crate::syntax::asm_option;
use crate::types::asm::{self as typed_asm, AsmReg, RegClass};

/// The target features with instructions of their own that the assembler
/// asks for, and its names for them.
const EXTENSIONS: [(&str, &str); 31] = [
    ("aes", "aes"),
    ("bf16", "bf16"),
    ("crc", "crc"),
    ("cssc", "cssc"),
    ("dotprod", "dotprod"),
    ("faminmax", "faminmax"),
    ("fcma", "fcma"),
    ("fhm", "fp16fml"),
    ("flagm", "flagm"),
    ("fp16", "fp16"),
    ("fp8", "fp8"),
    ("frintts", "frintts"),
    ("hbc", "hbc"),
    ("i8mm", "i8mm"),
    ("jsconv", "jscvt"),
    ("lor", "lor"),
    ("lse", "lse"),
    ("lse128", "lse128"),
    ("lut", "lut"),
    ("mops", "mops"),
    ("mte", "memtag"),
    ("paca", "pauth"),
    ("rcpc", "rcpc"),
    ("rcpc2", "rcpc2"),
    ("rcpc3", "rcpc3"),
    ("rdm", "rdm"),
    ("sb", "sb"),
    ("sha2", "sha2"),
    ("sha3", "sha3"),
    ("sm4", "sm4"),
    ("wfxt", "wfxt"),
];

/// Register `reg`'s LowIR groups, whether it is a vector register, and a
/// discarded output's type there.
pub(super) fn operand_regs(reg: AsmReg) -> Option<(AsmRegs, bool, Option<Ty>)> {
    Some(match reg {
        AsmReg::Class(RegClass::Reg) => (AsmRegs::ArmGeneral, false, Some(Ty::I64)),
        AsmReg::Class(RegClass::Vreg) => (AsmRegs::ArmVector(32), true, None),
        AsmReg::Class(RegClass::VregLow16) => (AsmRegs::ArmVector(16), true, None),
        AsmReg::Explicit { family, .. } => {
            let name = REGISTERS.get(usize::from(family))?;
            (AsmRegs::Fixed(name), false, Some(Ty::I64))
        }
        AsmReg::Fixed {
            class: RegClass::Vreg,
            number,
        } => (AsmRegs::Fixed(XMM.get(usize::from(number))?), true, None),
        _ => return None,
    })
}

/// The bits of `reg` that modifier `modifier` (0 for none) names: `x1`,
/// `w1`; `b1` to `q1`, or 0 for `v1`.
pub(super) fn view(reg: Option<AsmReg>, modifier: u8) -> u16 {
    match modifier {
        b'b' => 8,
        b'h' => 16,
        b's' | b'w' => 32,
        b'd' | b'x' => 64,
        b'q' => 128,
        0 if reg == Some(AsmReg::Class(RegClass::Reg)) => 64,
        _ => 0,
    }
}

/// `clobber_abi`'s registers (rustc's `clobbered_regs`) after the block's
/// operands: `x0`..`x18`, `x30` and all vector registers but those of
/// outputs, each a late discarded output.
pub(super) fn abi_clobbers(
    options: u16,
    block: &[typed_asm::AsmOperand],
    operands: &mut Vec<AsmOperand>,
) {
    if options & asm_option::CLOBBERS == 0 {
        return;
    }
    let output = |reg: AsmReg| block.iter().any(|o| o.is_output() && o.reg == reg);
    let general = (0..19)
        .chain([30])
        .map(|family| AsmReg::Explicit { family, bits: 64 });
    let vector = (0..32).map(|number| AsmReg::Fixed {
        class: RegClass::Vreg,
        number,
    });
    for reg in general.chain(vector).filter(|&reg| !output(reg)) {
        let Some((regs, _, ty)) = operand_regs(reg) else {
            continue;
        };
        operands.push(AsmOperand {
            bytes: 16,
            ty,
            input: NONE,
            output: NONE,
            access: 2,
            storage: false,
            early: false,
            regs,
        });
    }
}

impl Lower<'_> {
    /// Names the extensions the function enables before its block `pieces`,
    /// which the assembler reads by itself.
    pub(in crate::lower) fn arm_extensions(&self, pieces: &mut Vec<AsmPiece>) {
        let mut names = String::new();
        for (feature, name) in EXTENSIONS {
            if self.enables(feature) {
                names.push_str(".arch_extension ");
                names.push_str(name);
                names.push('\n');
            }
        }
        if !names.is_empty() && !pieces.is_empty() {
            pieces.insert(0, AsmPiece::Text(names.into()));
        }
    }
}
