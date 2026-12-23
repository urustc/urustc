//! The program's assembly templates: each
//! template's operands, their one alternative of single-register groups,
//! its clobbers and its pieces, as [`crate::lowered::text`] writes them.

use super::values::{self, Ctx};
use super::{Encoder, memory};
use crate::lowered::{self, AsmRegs, Assembly, InlineAsm, Ty};
use urc_lowir::lowir_assembly_builder_h::asm_model_h::{
    AL_IMMEDIATE, AL_REGISTER, AL_SYMBOL, AO_READ, AP_SIDE_EFFECT, Alternative, Dialect, Format,
    Memory, Operand, Piece, PieceKind, Register, RegisterBank, RegisterGroup, Template,
    kNoId as NO_ID,
};
use urc_lowir::lowir_assembly_builder_h::{PacketInput, add_assembly};
use urc_lowir::lowir_instruction_h::DebugLocation;
use urc_lowir::lowir_types_h::Type;

/// The clobber-only banks and each one's register width.
const CLOBBERS: [(RegisterBank, u16); 3] = [
    (RegisterBank::X87, 80),
    (RegisterBank::Mmx, 64),
    (RegisterBank::Tile, 8192),
];

/// The general registers an operand may take, by number: `rax`, `rcx`,
/// `rdx`, `rsi`, `rdi` and `r8` to `r15`.
const GENERAL: [u8; 13] = [0, 1, 2, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// The bank and number of the register named `name`.
fn register(name: &str) -> Option<(RegisterBank, u8)> {
    const NAMED: [&str; 8] = ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi"];
    if let Some(number) = NAMED.iter().position(|&named| named == name) {
        return Some((RegisterBank::Gpr, number as u8));
    }
    let (bank, digits, limit) = if let Some(digits) = name.strip_prefix("xmm") {
        (RegisterBank::Vector, digits, 32)
    } else if let Some(digits) = name.strip_prefix('k') {
        (RegisterBank::Mask, digits, 8)
    } else {
        (RegisterBank::Gpr, name.strip_prefix('r')?, 16)
    };
    let number: u8 = digits.parse().ok()?;
    let plain = !digits.starts_with('0') || digits.len() == 1;
    (plain && number < limit && (bank != RegisterBank::Gpr || number >= 8))
        .then_some((bank, number))
}

/// One template's tables.
#[derive(Default)]
struct Tables {
    text: Vec<u8>,
    operands: Vec<Operand>,
    /// Each operand's type.
    types: Vec<Type>,
    alternatives: Vec<Alternative>,
    groups: Vec<RegisterGroup>,
    registers: Vec<Register>,
    pieces: Vec<Piece>,
    clobbers: Vec<Register>,
}

impl Tables {
    /// An operand of type `ty` and its one alternative at `locations`, a group for each of `registers`, each as wide as the
    /// operand.
    fn operand(
        &mut self,
        ty: Type,
        mut operand: Operand,
        (locations, early): (u8, bool),
        registers: &[(RegisterBank, u8)],
    ) {
        operand.first_alternative = self.alternatives.len() as u32;
        operand.alternative_count = 1;
        self.operands.push(operand);
        self.types.push(ty);
        self.alternatives.push(Alternative {
            first_group: self.groups.len() as u32,
            group_count: registers.len() as u16,
            locations,
            early_write: early,
            ..Alternative::default()
        });
        for &(bank, number) in registers {
            self.groups.push(RegisterGroup {
                first_register: self.registers.len() as u32,
                register_count: 1,
            });
            self.registers.push(Register {
                bank,
                number,
                ..Register::default()
            });
        }
    }

    /// A piece of the template's own text.
    fn text(&mut self, text: &str) {
        self.pieces.push(Piece {
            first: self.text.len() as u32,
            count: text.len() as u32,
            ..Piece::default()
        });
        self.text.extend_from_slice(text.as_bytes());
    }

    /// The template's parts under `header`, which counts them.
    fn packet(&self, header: Template) -> PacketInput<'_> {
        PacketInput {
            definition: Template {
                operand_count: self.operands.len() as u32,
                piece_count: self.pieces.len() as u32,
                clobber_count: self.clobbers.len() as u32,
                ..header
            },
            text: &self.text,
            operands: &self.operands,
            alternatives: &self.alternatives,
            groups: &self.groups,
            immediates: &[],
            pieces: &self.pieces,
            registers: &self.registers,
            clobbers: &self.clobbers,
        }
    }
}

/// The header of the templates the compiler writes itself: Intel
/// syntax, memory read and written, a side effect and `arguments`
/// arguments.
fn own(arguments: u32) -> Template {
    Template {
        dialect: Dialect::Intel,
        memory: Memory::ReadWrite,
        properties: AP_SIDE_EFFECT,
        argument_count: arguments,
        state_write: 0,
        ..Template::default()
    }
}

/// The registers an operand's class offers, in the text's order.
fn offered(regs: AsmRegs) -> Result<Vec<(RegisterBank, u8)>, String> {
    let general = |count: usize| {
        GENERAL[..count]
            .iter()
            .map(|&number| (RegisterBank::Gpr, number))
            .collect()
    };
    Ok(match regs {
        AsmRegs::General => general(GENERAL.len()),
        AsmRegs::Abcd => general(3),
        AsmRegs::Xmm => (0..16)
            .map(|number| (RegisterBank::Vector, number))
            .collect(),
        AsmRegs::Zmm => (0..32)
            .map(|number| (RegisterBank::Vector, number))
            .collect(),
        AsmRegs::Kreg => (1..8).map(|number| (RegisterBank::Mask, number)).collect(),
        AsmRegs::Fixed(name) => match register(name) {
            Some(fixed) => vec![fixed],
            None => return Err(format!("assembly register {name} has no number")),
        },
        AsmRegs::Immediate | AsmRegs::Symbol => Vec::new(),
    })
}

/// A source assembly block's tables, header and argument contexts.
fn inline(asm: &InlineAsm) -> Result<(Tables, Template, Box<[Ctx]>), String> {
    let mut tables = Tables::default();
    let mut contexts = vec![Ctx::Wide; asm.args as usize];
    for o in &asm.operands {
        let (ty, read) = match (o.ty, o.bytes) {
            (Some(ty), _) => (values::scalar(ty), Ctx::of(ty)),
            (None, 32) => (values::object((32, 32)), Ctx::Word),
            (None, 64) => (values::object((64, 64)), Ctx::Word),
            (None, _) => (values::scalar(Ty::V128), Ctx::Word),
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
        let operand = Operand {
            input: index(o.input),
            output: index(o.output),
            flags: o.access,
            input_storage: o.storage,
            ..Operand::default()
        };
        let alternative = match o.regs {
            AsmRegs::Immediate => (AL_IMMEDIATE, false),
            AsmRegs::Symbol => (AL_SYMBOL, false),
            _ => (AL_REGISTER, o.early),
        };
        tables.operand(ty, operand, alternative, &offered(o.regs)?);
    }
    for bit in (0..24u32).filter(|&bit| asm.clobbers & 1u32 << bit != 0) {
        let (bank, bits) = CLOBBERS[(bit / 8) as usize];
        tables.clobbers.push(Register {
            bank,
            number: (bit % 8) as u8,
            bits,
            ..Register::default()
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
                tables.pieces.push(Piece {
                    kind: PieceKind::Operand,
                    format: match value {
                        true => Format::Bare,
                        false => Format::Default,
                    },
                    bits,
                    offset: shift,
                    operand,
                    ..Piece::default()
                });
            }
        }
    }
    let memory = match asm.memory {
        "none" => Memory::None,
        "read" => Memory::Read,
        "write" => Memory::Write,
        "readwrite" => Memory::ReadWrite,
        other => return Err(format!("assembly memory effect {other} has no number")),
    };
    let header = Template {
        dialect: match asm.att {
            true => Dialect::Att,
            false => Dialect::Intel,
        },
        memory,
        properties: u16::from(asm.properties),
        state_read: u32::from(asm.state_read),
        state_write: u32::from(asm.state_write),
        argument_count: asm.args,
        ..Template::default()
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
                    let operand = Operand {
                        input: 0,
                        flags: AO_READ,
                        ..Operand::default()
                    };
                    tables.operand(
                        values::scalar(Ty::Ptr),
                        operand,
                        (AL_REGISTER, false),
                        &offered(AsmRegs::General)?,
                    );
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
            let nowhere = DebugLocation {
                file: 0,
                line: 0,
                column: 0,
                scope: 0,
            };
            let packet = tables.packet(header);
            let id =
                add_assembly(&mut self.program, &packet, &tables.types, nowhere).map_err(memory)?;
            if id as usize != at {
                return Err(String::from("an assembly template is out of order"));
            }
            self.templates.push(contexts);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{RegisterBank, register};

    #[test]
    fn registers_have_the_backend_numbers() {
        assert_eq!(register("rax"), Some((RegisterBank::Gpr, 0)));
        assert_eq!(register("rsi"), Some((RegisterBank::Gpr, 6)));
        assert_eq!(register("r8"), Some((RegisterBank::Gpr, 8)));
        assert_eq!(register("r15"), Some((RegisterBank::Gpr, 15)));
        assert_eq!(register("xmm0"), Some((RegisterBank::Vector, 0)));
        assert_eq!(register("xmm31"), Some((RegisterBank::Vector, 31)));
        assert_eq!(register("k7"), Some((RegisterBank::Mask, 7)));
        for unknown in ["r16", "r7", "xmm32", "k8", "eax", "xmm01", "st(0)", ""] {
            assert_eq!(register(unknown), None, "{unknown}");
        }
    }
}
