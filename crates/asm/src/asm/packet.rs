use super::asm_model_h as model;
use crate::compat::{
    arena_slice::{ListLink, PackedCellSlice},
    byte_string::ByteString,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct InputConstant {
    pub bits: model::Bits,
    pub present: bool,
}
pub struct Packet {
    // Pack `text` (`*const u8` + `u32`) with `definition` (`model::Template`,
    // align 4) to preserve the exact 184-byte layout and arena request.
    pub text: PackedCellSlice<u8, model::Template>,
    pub operands: ListLink<model::Operand>,
    pub alternatives: ListLink<model::Alternative>,
    pub groups: ListLink<model::RegisterGroup>,
    pub immediates: ListLink<model::Immediate>,
    pub pieces: ListLink<model::Piece>,
    pub registers: ListLink<model::Register>,
    pub clobbers: ListLink<model::Register>,
    pub constants: ListLink<InputConstant>,
}
impl Default for Packet {
    fn default() -> Self {
        Self::with_definition(model::Template::default())
    }
}

impl Packet {
    #[inline]
    pub fn with_definition(definition: model::Template) -> Self {
        Self {
            text: PackedCellSlice::empty(definition),
            operands: ListLink::none(),
            alternatives: ListLink::none(),
            groups: ListLink::none(),
            immediates: ListLink::none(),
            pieces: ListLink::none(),
            registers: ListLink::none(),
            clobbers: ListLink::none(),
            constants: ListLink::none(),
        }
    }

    #[inline(always)]
    pub fn definition(&self) -> model::Template {
        self.text.aux
    }

    /// The basic-asm lowering needs only the text and the ordered pieces.
    #[inline]
    pub fn text_pieces(&self) -> (&[u8], &[model::Piece]) {
        if self.pieces.empty() {
            return (&[], &[]);
        }
        (self.text.as_slice(), self.pieces.as_slice())
    }

    /// The LowIR builder copies these member views before the loan ends.
    #[inline]
    pub fn input(&self) -> PacketInput<'_> {
        PacketInput {
            definition: self.text.aux,
            text: self.text.as_slice(),
            operands: self.operands.as_slice(),
            alternatives: self.alternatives.as_slice(),
            groups: self.groups.as_slice(),
            immediates: self.immediates.as_slice(),
            pieces: self.pieces.as_slice(),
            registers: self.registers.as_slice(),
            clobbers: self.clobbers.as_slice(),
        }
    }
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<Packet>() == 184 && std::mem::align_of::<Packet>() == 8);

/// The read-only packet inputs that the LowIR importer actually consumes.
#[derive(Default)]
pub struct PacketInput<'a> {
    pub definition: model::Template,
    pub text: &'a [u8],
    pub operands: &'a [model::Operand],
    pub alternatives: &'a [model::Alternative],
    pub groups: &'a [model::RegisterGroup],
    pub immediates: &'a [model::Immediate],
    pub pieces: &'a [model::Piece],
    pub registers: &'a [model::Register],
    pub clobbers: &'a [model::Register],
}
pub struct PacketBuilder {
    pub definition: model::Template,
    pub text: ByteString,
    pub operands: Vec<model::Operand>,
    pub alternatives: Vec<model::Alternative>,
    pub groups: Vec<model::RegisterGroup>,
    pub immediates: Vec<model::Immediate>,
    pub pieces: Vec<model::Piece>,
    pub registers: Vec<model::Register>,
    pub clobbers: Vec<model::Register>,
    pub constants: Vec<InputConstant>,
}
impl Default for PacketBuilder {
    fn default() -> Self {
        Self {
            definition: model::Template::default(),
            text: ByteString::new(),
            operands: Vec::new(),
            alternatives: Vec::new(),
            groups: Vec::new(),
            immediates: Vec::new(),
            pieces: Vec::new(),
            registers: Vec::new(),
            clobbers: Vec::new(),
            constants: Vec::new(),
        }
    }
}
impl Drop for PacketBuilder {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.constants));
        drop(std::mem::take(&mut self.clobbers));
        drop(std::mem::take(&mut self.registers));
        drop(std::mem::take(&mut self.pieces));
        drop(std::mem::take(&mut self.immediates));
        drop(std::mem::take(&mut self.groups));
        drop(std::mem::take(&mut self.alternatives));
        drop(std::mem::take(&mut self.operands));
    }
}
const FIXED_VECTOR: u8 = 33;

/// A register variable's register in one number: general register `n` is
/// `n + 1` and vector register `n` is `n + 33`.
pub fn fixed_register(register: &model::Register) -> u8 {
    match register.bank {
        model::RegisterBank::Vector => FIXED_VECTOR + register.number,
        _ => register.number + 1,
    }
}

/// The bank and number of [`fixed_register`]'s nonzero `code`.
pub(super) fn fixed_bank(code: u8) -> (model::RegisterBank, u8) {
    match code.checked_sub(FIXED_VECTOR) {
        Some(number) => (model::RegisterBank::Vector, number),
        None => (model::RegisterBank::Gpr, code - 1),
    }
}

pub struct GnuOperand {
    pub name: ByteString,
    pub constraint: ByteString,
    pub bits: u32,
    pub fixed_output: u32,
    /// The register that the operand's variable names ([`fixed_register`]),
    /// or zero.
    pub fixed_register: u8,
    pub output: bool,
    pub label: bool,
    pub is_volatile: bool,
}
impl Default for GnuOperand {
    fn default() -> Self {
        Self {
            name: ByteString::new(),
            constraint: ByteString::new(),
            bits: 0,
            fixed_output: model::kNoId,
            fixed_register: 0,
            output: false,
            label: false,
            is_volatile: false,
        }
    }
}
impl Drop for GnuOperand {
    fn drop(&mut self) {
        drop(std::mem::replace(&mut self.constraint, ByteString::new()));
    }
}

pub use super::assembly_gnu_template_cpp::gnu_packet;
