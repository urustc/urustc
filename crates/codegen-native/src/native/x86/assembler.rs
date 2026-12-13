//! Translation of dev/src/native/x86/assembler.h.
//! Out-of-line instruction declarations, including bswap/test_ri/step and
//! label/symbol transfers, are implemented in the separately mapped assembler_cpp.
use crate::compat::{BadAlloc, vector};
pub use crate::emitter_cpp::OwnerAssembler;
use crate::image_h::Image;
use crate::registers_h::{Reg, kNoReg};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FixupKind {
    Address,
    SignedAddress,
    Got,
    TpOff,
    GotTpOff,
    Tlv,
    I386Got,
    I386GotPc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeFixup {
    pub offset: u32,
    pub target: u32,
    pub addend: i64,
    pub subtrahend: u32,
    pub end: u8,
    pub absolute: bool,
    pub branch: bool,
    pub kind: FixupKind,
}

#[derive(Clone, Copy)]
pub struct CodeString {
    pub offset: u32,
    pub size: u32,
}

#[derive(Clone, Copy)]
pub struct CodeLabelReference {
    pub offset: u32,
    pub base: u32,
    pub target: u32,
    pub size: u8,
}

pub const kNoLabel: u32 = 0xffff_ffff;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RM {
    pub is_reg: bool,
    pub reg: Reg,
    pub base: Reg,
    pub index: Reg,
    pub scale: u8,
    pub absolute_symbol: bool,
    pub address32: bool,
    pub address16: bool,
    pub ip_relative: bool,
    pub disp: i64,
    pub symbol: u32,
    pub subtrahend: u32,
    pub label: u32,
}
impl Default for RM {
    fn default() -> Self {
        Self {
            is_reg: true,
            reg: kNoReg,
            base: kNoReg,
            index: kNoReg,
            scale: 1,
            absolute_symbol: false,
            address32: false,
            address16: false,
            ip_relative: false,
            disp: 0,
            symbol: 0xffff_ffff,
            subtrahend: 0xffff_ffff,
            label: 0xffff_ffff,
        }
    }
}
impl RM {
    pub fn r(reg: Reg) -> Self {
        let defaults = Self::default();

        Self { reg, ..defaults }
    }
    pub fn m(base: Reg, disp: impl Into<i64>, index: Reg, scale: u8) -> Self {
        let defaults = Self::default();

        Self {
            is_reg: false,
            base,
            index,
            scale,
            disp: disp.into(),
            ..defaults
        }
    }
    pub fn rip(symbol: u32, addend: impl Into<i64>) -> Self {
        let defaults = Self::default();

        Self {
            is_reg: false,
            symbol,
            ip_relative: true,
            disp: addend.into(),
            ..defaults
        }
    }
    pub fn uses(&self, r: Reg) -> bool {
        if self.is_reg {
            self.reg == r
        } else {
            self.base == r || self.index == r
        }
    }
    pub fn displaced(&self, delta: i32) -> Self {
        let mut rm = *self;
        rm.disp = rm.disp.wrapping_add(i64::from(delta));
        rm
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct LabelRef {
    pub offset: u32,
    pub label: u32,
    pub size: u8,
    pub end: u8,
    pub base: u32,
}

/// Backing byte buffer for an x86 assembler.
pub trait CodeSink {
    fn code(&self) -> &Vec<u8>;
    fn code_mut(&mut self) -> &mut Vec<u8>;
}

/// Zero-sized placeholder sink for a detached assembler whose buffers are kept
/// on an idle `FunctionEmitter`.
#[derive(Default)]
pub struct NoCode;

impl CodeSink for &mut Vec<u8> {
    #[inline(always)]
    fn code(&self) -> &Vec<u8> {
        self
    }
    #[inline(always)]
    fn code_mut(&mut self) -> &mut Vec<u8> {
        self
    }
}

impl CodeSink for &mut Image {
    #[inline(always)]
    fn code(&self) -> &Vec<u8> {
        &self.text_
    }
    #[inline(always)]
    fn code_mut(&mut self) -> &mut Vec<u8> {
        &mut self.text_
    }
}

/// Dynamic byte-sink target used by `Assembler<'a>` so standalone code vectors
/// and `OwnerAssembler<'a>` share one type without raw pointers.
pub enum CodeTarget<'a> {
    Bytes(&'a mut Vec<u8>),
    Image(&'a mut Image),
}

impl CodeSink for CodeTarget<'_> {
    #[inline(always)]
    fn code(&self) -> &Vec<u8> {
        match self {
            Self::Bytes(code) => code,
            Self::Image(image) => &image.text_,
        }
    }
    #[inline(always)]
    fn code_mut(&mut self) -> &mut Vec<u8> {
        match self {
            Self::Bytes(code) => code,
            Self::Image(image) => &mut image.text_,
        }
    }
}

/// The x86 assembler, parameterized over its code sink `S`.
pub struct AssemblerCore<S = NoCode> {
    pub(crate) code_: S,
    pub(crate) fixups_: Vec<CodeFixup>,
    pub(crate) label_pos_: Vec<i32>,
    pub(crate) label_refs_: Vec<LabelRef>,
    pub(crate) strings_: Vec<CodeString>,
    pub(crate) record_strings_: bool,
    pub(crate) word_mode_: u8,
}

/// The x86 assembler writing an externally owned byte vector or image text
/// buffer (C++ `std::vector<uint8_t>& code_`).
pub type Assembler<'a> = AssemblerCore<CodeTarget<'a>>;

impl Default for AssemblerCore<NoCode> {
    #[inline]
    fn default() -> Self {
        Self::detached()
    }
}

impl AssemblerCore<NoCode> {
    #[inline]
    pub fn detached() -> Self {
        Self::with_sink(NoCode)
    }
}

/// The encoder's remaining owners after the last byte or label demand.
/// Field order keeps the original C++ assembler destruction order.
pub(crate) struct EncodedFixups {
    _strings: Vec<CodeString>,
    _label_refs: Vec<LabelRef>,
    _label_pos: Vec<i32>,
    fixups: Vec<CodeFixup>,
}

impl EncodedFixups {
    pub(crate) fn fixups(&self) -> &[CodeFixup] {
        &self.fixups
    }
}

impl<S> AssemblerCore<S> {
    #[inline(always)]
    pub(crate) fn with_sink(code_: S) -> Self {
        Self {
            code_,
            fixups_: Vec::new(),
            label_pos_: Vec::new(),
            label_refs_: Vec::new(),
            strings_: Vec::new(),
            record_strings_: false,
            word_mode_: 64,
        }
    }
    pub fn set_word_mode(&mut self, bits: u32) {
        self.word_mode_ = bits as u8;
    }
    #[inline(always)]
    pub fn word_mode(&self) -> u32 {
        u32::from(self.word_mode_)
    }
    #[inline(always)]
    pub fn fixups(&mut self) -> &mut Vec<CodeFixup> {
        &mut self.fixups_
    }
    /// Release the external byte borrow without freeing metadata that is
    /// still in scope for fixup processing.
    pub(crate) fn into_encoded_fixups(mut self) -> EncodedFixups {
        EncodedFixups {
            _strings: std::mem::take(&mut self.strings_),
            _label_refs: std::mem::take(&mut self.label_refs_),
            _label_pos: std::mem::take(&mut self.label_pos_),
            fixups: std::mem::take(&mut self.fixups_),
        }
    }

    pub fn record_strings(&mut self, enabled: bool) {
        self.record_strings_ = enabled;
    }
    pub fn strings(&self) -> &[CodeString] {
        &self.strings_
    }
    pub fn bound(&self, label: u32) -> bool {
        self.label_pos_[label as usize] >= 0
    }
    pub fn label_position(&self, label: u32) -> i32 {
        self.label_pos_[label as usize]
    }
    #[inline(always)]
    pub(crate) fn word_width(&self, bytes: u32) -> u32 {
        if self.word_mode_ < 64 && bytes == 8 {
            4
        } else {
            bytes
        }
    }
}

impl<S: CodeSink> AssemblerCore<S> {
    #[inline]
    pub fn word_prefix(&mut self) -> Result<(), BadAlloc> {
        if self.word_mode_ == 16 {
            self.byte(0x66)?;
        }
        Ok(())
    }
    #[inline]
    pub fn byte(&mut self, b: u8) -> Result<(), BadAlloc> {
        vector::push(self.code(), b)
    }
    pub fn ret(&mut self) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0xc3)
    }
    /// Temporarily borrow this assembler's metadata and underlying byte buffer
    /// as a standard `Assembler<'_>` without allocating.
    pub(crate) fn with_target<R>(&mut self, f: impl FnOnce(&mut Assembler<'_>) -> R) -> R {
        struct Restore<'a> {
            dst_fixups: &'a mut Vec<CodeFixup>,
            dst_label_pos: &'a mut Vec<i32>,
            dst_label_refs: &'a mut Vec<LabelRef>,
            dst_strings: &'a mut Vec<CodeString>,
            dst_record_strings: &'a mut bool,
            dst_word_mode: &'a mut u8,
            asm: Assembler<'a>,
        }
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                *self.dst_fixups = std::mem::take(&mut self.asm.fixups_);
                *self.dst_label_pos = std::mem::take(&mut self.asm.label_pos_);
                *self.dst_label_refs = std::mem::take(&mut self.asm.label_refs_);
                *self.dst_strings = std::mem::take(&mut self.asm.strings_);
                *self.dst_record_strings = self.asm.record_strings_;
                *self.dst_word_mode = self.asm.word_mode_;
            }
        }
        let fixups_ = std::mem::take(&mut self.fixups_);
        let label_pos_ = std::mem::take(&mut self.label_pos_);
        let label_refs_ = std::mem::take(&mut self.label_refs_);
        let strings_ = std::mem::take(&mut self.strings_);
        let record_strings_ = self.record_strings_;
        let word_mode_ = self.word_mode_;
        let mut guard = Restore {
            asm: AssemblerCore {
                code_: CodeTarget::Bytes(self.code_.code_mut()),
                fixups_,
                label_pos_,
                label_refs_,
                strings_,
                record_strings_,
                word_mode_,
            },
            dst_fixups: &mut self.fixups_,
            dst_label_pos: &mut self.label_pos_,
            dst_label_refs: &mut self.label_refs_,
            dst_strings: &mut self.strings_,
            dst_record_strings: &mut self.record_strings_,
            dst_word_mode: &mut self.word_mode_,
        };
        f(&mut guard.asm)
    }
}

pub fn fits_i8(v: i64) -> bool {
    (-128..=127).contains(&v)
}
pub fn fits_i32(v: i64) -> bool {
    v >= i32::MIN as i64 && v <= i32::MAX as i64
}
pub fn fits_operation(v: i64, bytes: u32) -> bool {
    if bytes >= 8 {
        return fits_i32(v);
    }
    let limit = 1i64 << (8 * bytes);
    v >= -(limit / 2) && v < limit
}

impl<S> Drop for AssemblerCore<S> {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order. The external code
        // vector remains owned by the caller.
        drop(std::mem::take(&mut self.strings_));
        drop(std::mem::take(&mut self.label_refs_));
        drop(std::mem::take(&mut self.label_pos_));
        drop(std::mem::take(&mut self.fixups_));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_text_and_encoder_alternate_exclusive_loans() {
        let mut image = Image::new();
        let mut assembler = OwnerAssembler::new(&mut image);
        assembler.byte(0x90).unwrap();
        {
            let (image, fixups) = assembler.owner_fixups();
            image.text().push(0x90);
            assert!(fixups.is_empty());
        }
        assert_eq!(assembler.size(), 2);
        assembler.byte(0xc3).unwrap();
        assert_eq!(assembler.owner().text_const(), &[0x90, 0x90, 0xc3]);
        drop(assembler);
        assert_eq!(image.text_const(), &[0x90, 0x90, 0xc3]);
    }

    #[test]
    fn finished_assembler_keeps_metadata_and_releases_code() {
        let mut code = Vec::new();
        let mut asm = Assembler::over(&mut code);
        asm.byte(0x90).unwrap();
        asm.fixups().push(CodeFixup {
            offset: 0,
            target: 7,
            addend: 0,
            subtrahend: kNoLabel,
            end: 1,
            absolute: false,
            branch: false,
            kind: FixupKind::Address,
        });
        asm.strings_.push(CodeString { offset: 0, size: 1 });
        asm.label_pos_.push(0);
        asm.label_refs_.push(LabelRef {
            offset: 0,
            label: 0,
            size: 1,
            end: 1,
            base: 0,
        });
        let fixups = asm.fixups_.as_ptr();
        let strings = asm.strings_.as_ptr();
        let labels = asm.label_pos_.as_ptr();
        let references = asm.label_refs_.as_ptr();

        let metadata = asm.into_encoded_fixups();
        code.push(0xc3);
        assert_eq!(code, [0x90, 0xc3]);
        assert_eq!(metadata.fixups()[0].target, 7);
        assert_eq!(metadata.fixups().as_ptr(), fixups);
        assert_eq!(metadata._strings.as_ptr(), strings);
        assert_eq!(metadata._label_pos.as_ptr(), labels);
        assert_eq!(metadata._label_refs.as_ptr(), references);
    }
}
