//! The program's assembly templates in the library's records: each
//! template's operands, their one alternative of single-register groups,
//! its clobbers and its pieces, as [`crate::lowered::text`] writes them.

use super::Encoder;
use super::records::{self, AsmAlternative, AsmGroup, AsmOperand, AsmPiece, AsmRegister, NO_ID};
use super::values::{self, Ctx};
use crate::lowered::{self, AsmRegs, Assembly, InlineAsm, Ty};

/// `CPPGM_ASM_BANK_*`.
const GPR: u8 = 0;
const VECTOR: u8 = 1;
const MASK: u8 = 2;
/// The clobber-only banks from `CPPGM_ASM_BANK_X87` and each one's
/// register width.
const CLOBBERS: [(u8, u16); 3] = [(3, 80), (4, 64), (5, 8192)];
/// `CPPGM_ASM_LOCATION_*`.
const REGISTER: u8 = 1;
const IMMEDIATE: u8 = 4;
const SYMBOL: u8 = 8;
/// `CPPGM_ASM_DIALECT_INTEL`, `CPPGM_ASM_MEMORY_READ_WRITE`,
/// `CPPGM_ASM_PROPERTY_SIDE_EFFECT`, `CPPGM_ASM_OPERAND_READ`.
const INTEL: u8 = 1;
const READ_WRITE: u8 = 3;
const SIDE_EFFECT: u16 = 1;
const READ: u8 = 1;

/// The general registers an operand may take, by number: `rax`, `rcx`,
/// `rdx`, `rsi`, `rdi` and `r8` to `r15`.
const GENERAL: [u8; 13] = [0, 1, 2, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// The bank and number of the register named `name`.
fn register(name: &str) -> Option<(u8, u8)> {
    const NAMED: [&str; 8] = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"];
    if let Some(number) = NAMED.iter().position(|&named| named == name) {
        return Some((GPR, number as u8));
    }
    let (bank, digits, limit) = if let Some(digits) = name.strip_prefix("xmm") {
        (VECTOR, digits, 32)
    } else if let Some(digits) = name.strip_prefix('k') {
        (MASK, digits, 8)
    } else {
        (GPR, name.strip_prefix('r')?, 16)
    };
    let number: u8 = digits.parse().ok()?;
    let plain = !digits.starts_with('0') || digits.len() == 1;
    (plain && number < limit && (bank != GPR || number >= 8)).then_some((bank, number))
}

/// One template's tables.
#[derive(Default)]
struct Tables {
    text: Vec<u8>,
    operands: Vec<AsmOperand>,
    alternatives: Vec<AsmAlternative>,
    groups: Vec<AsmGroup>,
    registers: Vec<AsmRegister>,
    pieces: Vec<AsmPiece>,
    clobbers: Vec<AsmRegister>,
}

impl Tables {
    /// An operand of type word `ty` and its one alternative at
    /// `locations`, a group for each of `registers`, each as wide as the
    /// operand.
    fn operand(
        &mut self,
        mut operand: AsmOperand,
        (locations, early): (u8, bool),
        registers: &[(u8, u8)],
    ) {
        operand.first_alternative = self.alternatives.len() as u32;
        operand.alternative_count = 1;
        self.operands.push(operand);
        self.alternatives.push(AsmAlternative {
            first_group: self.groups.len() as u32,
            matching: NO_ID,
            group_count: registers.len() as u16,
            locations,
            early_write: u8::from(early),
            ..AsmAlternative::default()
        });
        for &(bank, number) in registers {
            self.groups.push(AsmGroup {
                first_register: self.registers.len() as u32,
                register_count: 1,
                ..AsmGroup::default()
            });
            self.registers.push(AsmRegister {
                bank,
                number,
                ..AsmRegister::default()
            });
        }
    }

    /// A piece of the template's own text.
    fn text(&mut self, text: &str) {
        self.pieces.push(AsmPiece {
            operand: NO_ID,
            first: self.text.len() as u32,
            count: text.len() as u32,
            ..AsmPiece::default()
        });
        self.text.extend_from_slice(text.as_bytes());
    }

    fn template(&self, header: records::Assembly<'static>) -> records::Assembly<'_> {
        records::Assembly {
            text: &self.text,
            operands: &self.operands,
            alternatives: &self.alternatives,
            groups: &self.groups,
            registers: &self.registers,
            immediates: &[],
            pieces: &self.pieces,
            clobbers: &self.clobbers,
            ..header
        }
    }
}

/// The header of the templates the compiler writes itself: Intel
/// syntax, memory read and written, a side effect and `arguments`
/// arguments.
fn own(arguments: u32) -> records::Assembly<'static> {
    records::Assembly {
        dialect: INTEL,
        memory: READ_WRITE,
        properties: SIDE_EFFECT,
        argument_count: arguments,
        ..records::Assembly::default()
    }
}

/// The registers an operand's class offers, in the text's order.
fn offered(regs: AsmRegs) -> Result<Vec<(u8, u8)>, String> {
    let general = |count: usize| {
        GENERAL[..count]
            .iter()
            .map(|&number| (GPR, number))
            .collect()
    };
    Ok(match regs {
        AsmRegs::General => general(GENERAL.len()),
        AsmRegs::Abcd => general(3),
        AsmRegs::Xmm => (0..16).map(|number| (VECTOR, number)).collect(),
        AsmRegs::Zmm => (0..32).map(|number| (VECTOR, number)).collect(),
        AsmRegs::Kreg => (1..8).map(|number| (MASK, number)).collect(),
        AsmRegs::Fixed(name) => match register(name) {
            Some(fixed) => vec![fixed],
            None => return Err(format!("assembly register {name} has no number")),
        },
        AsmRegs::Immediate | AsmRegs::Symbol => Vec::new(),
    })
}

/// A source assembly block's tables, header and argument contexts.
fn inline(asm: &InlineAsm) -> Result<(Tables, records::Assembly<'static>, Box<[Ctx]>), String> {
    let mut tables = Tables::default();
    let mut contexts = vec![Ctx::Wide; asm.args as usize];
    for o in &asm.operands {
        let (ty, read) = match (o.ty, o.bytes) {
            (Some(ty), _) => (values::scalar(ty), Ctx::of(ty)),
            (None, 32) => (values::object((32, 32)), Ctx::Word),
            (None, 64) => (values::object((64, 64)), Ctx::Word),
            (None, _) => (values::V128, Ctx::Word),
        };
        // An argument is read as the operand that takes it: an input
        // against the operand's type (its address when it stays in
        // storage), an output as an address.
        if let Some(context) = contexts.get_mut(o.input as usize) {
            *context = if o.storage { Ctx::Word } else { read };
        }
        if let Some(context) = contexts.get_mut(o.output as usize) {
            *context = Ctx::Word;
        }
        let index = |at: u32| if at == crate::names::NONE { NO_ID } else { at };
        let operand = AsmOperand {
            ty,
            input: index(o.input),
            output: index(o.output),
            flags: o.access,
            input_storage: u8::from(o.storage),
            ..AsmOperand::default()
        };
        let alternative = match o.regs {
            AsmRegs::Immediate => (IMMEDIATE, false),
            AsmRegs::Symbol => (SYMBOL, false),
            _ => (REGISTER, o.early),
        };
        tables.operand(operand, alternative, &offered(o.regs)?);
    }
    for bit in (0..24u32).filter(|&bit| asm.clobbers & 1u32 << bit != 0) {
        let (bank, bits) = CLOBBERS[(bit / 8) as usize];
        tables.clobbers.push(AsmRegister {
            bank,
            number: (bit % 8) as u8,
            bits,
            ..AsmRegister::default()
        });
    }
    for piece in &asm.pieces {
        match piece {
            lowered::AsmPiece::Text(text) => tables.text(text),
            &lowered::AsmPiece::Use {
                operand,
                bits,
                shift,
            } => {
                // A value operand is used bare.
                let value = (asm.operands.get(operand as usize)).is_some_and(|o| o.regs.is_value());
                tables.pieces.push(AsmPiece {
                    kind: 1,
                    format: u8::from(value),
                    bits,
                    offset: shift,
                    operand,
                    ..AsmPiece::default()
                });
            }
        }
    }
    let memory = match asm.memory {
        "none" => 0,
        "read" => 1,
        "write" => 2,
        "readwrite" => READ_WRITE,
        other => return Err(format!("assembly memory effect {other} has no number")),
    };
    let header = records::Assembly {
        dialect: u8::from(!asm.att),
        memory,
        properties: u16::from(asm.properties),
        state_read: u32::from(asm.state_read),
        state_write: u32::from(asm.state_write),
        argument_count: asm.args,
        ..records::Assembly::default()
    };
    Ok((tables, header, contexts.into()))
}

impl Encoder<'_, '_, '_> {
    /// States the program's templates in order, so each one's ID is its
    /// place in [`crate::lowered::Program::assemblies`].
    pub(super) fn assemblies(&mut self) -> Result<(), String> {
        let p = self.p;
        for (at, &asm) in p.assemblies.iter().enumerate() {
            let mut tables = Tables::default();
            let (header, contexts): (_, Box<[Ctx]>) = match asm {
                Assembly::Inline(inline_at) => {
                    let (made, header, contexts) = inline(&p.inline_asms[inline_at as usize])?;
                    tables = made;
                    (header, contexts)
                }
                // One pointer read in any general register.
                Assembly::BlackBox => {
                    let operand = AsmOperand {
                        ty: values::PTR,
                        input: 0,
                        output: NO_ID,
                        flags: READ,
                        ..AsmOperand::default()
                    };
                    tables.operand(operand, (REGISTER, false), &offered(AsmRegs::General)?);
                    (own(1), Box::new([Ctx::of(Ty::Ptr)]))
                }
                Assembly::Fence => {
                    tables.text("mfence");
                    (own(0), Box::new([]))
                }
                Assembly::Pause => {
                    tables.text("pause");
                    (own(0), Box::new([]))
                }
                Assembly::Barrier => (own(0), Box::new([])),
            };
            let id = self.module.assembly(&tables.template(header))?;
            if id as usize != at {
                return Err(String::from(
                    "the LowIR library numbered an assembly template out of order",
                ));
            }
            self.templates.push(contexts);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{GPR, MASK, VECTOR, register};

    #[test]
    fn registers_have_the_backend_numbers() {
        assert_eq!(register("rax"), Some((GPR, 0)));
        assert_eq!(register("rsi"), Some((GPR, 6)));
        assert_eq!(register("r8"), Some((GPR, 8)));
        assert_eq!(register("r15"), Some((GPR, 15)));
        assert_eq!(register("xmm0"), Some((VECTOR, 0)));
        assert_eq!(register("xmm31"), Some((VECTOR, 31)));
        assert_eq!(register("k7"), Some((MASK, 7)));
        for unknown in ["r16", "r7", "xmm32", "k8", "eax", "xmm01", "st(0)", ""] {
            assert_eq!(register(unknown), None, "{unknown}");
        }
    }
}
