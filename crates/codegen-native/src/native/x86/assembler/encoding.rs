use crate::assembler_h::{
    AssemblerCore, CodeFixup, CodeLabelReference, CodeSink, CodeString, FixupKind, LabelRef, RM,
    fits_i8, fits_i32, kNoLabel,
};
use crate::backend_error_h::BackendError;
use crate::compat::{BadAlloc, decimal, vector};
use crate::emitter_cpp::Error;
use crate::registers_h::{Cond, RAX, RBP, RBX, RCX, RDI, RDX, RSI, RSP, Reg, kNoReg};

fn scale_bits(scale: u8) -> u32 {
    match scale {
        2 => 1,
        4 => 2,
        8 => 3,
        _ => 0,
    }
}
impl<S: CodeSink> AssemblerCore<S> {
    pub fn new_label(&mut self) -> Result<u32, BadAlloc> {
        crate::compat::cpp_try!(vector::push(&mut self.label_pos_, -1));
        Ok((self.label_pos_.len() - 1) as u32)
    }
    pub fn bind(&mut self, label: u32) {
        self.label_pos_[label as usize] = self.size() as i32;
    }
    pub fn reset_labels(&mut self) {
        self.label_pos_.clear();
        self.label_refs_.clear();
        self.strings_.clear();
    }
    pub fn append_string(&mut self, bytes: &[u8]) -> Result<(), BadAlloc> {
        if self.record_strings_ && !bytes.is_empty() {
            let span = CodeString {
                offset: self.size(),
                size: bytes.len() as u32,
            };
            vector::push(&mut self.strings_, span)?;
        }
        vector::insert_copy(self.code(), bytes)
    }
    pub fn nops(&mut self, mut bytes: u32) -> Result<(), BadAlloc> {
        static FORMS: [[u8; 10]; 10] = [
            [0x90, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [0x66, 0x90, 0, 0, 0, 0, 0, 0, 0, 0],
            [0x0f, 0x1f, 0x00, 0, 0, 0, 0, 0, 0, 0],
            [0x0f, 0x1f, 0x40, 0x00, 0, 0, 0, 0, 0, 0],
            [0x0f, 0x1f, 0x44, 0x00, 0x00, 0, 0, 0, 0, 0],
            [0x66, 0x0f, 0x1f, 0x44, 0x00, 0x00, 0, 0, 0, 0],
            [0x0f, 0x1f, 0x80, 0x00, 0x00, 0x00, 0x00, 0, 0, 0],
            [0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00, 0, 0],
            [0x66, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00, 0],
            [0x66, 0x2e, 0x0f, 0x1f, 0x84, 0x00, 0x00, 0x00, 0x00, 0x00],
        ];
        while bytes != 0 {
            let length = if bytes < 10 { bytes } else { 10 };
            crate::compat::cpp_try!(vector::insert_copy(
                self.code(),
                &FORMS[(length - 1) as usize][..length as usize],
            ));
            bytes -= length;
        }
        Ok(())
    }
    pub fn resolve_labels(&mut self) -> bool {
        let mut i = 0;
        while i < self.label_refs_.len() {
            let r = self.label_refs_[i];
            if self.label_pos_[r.label as usize] < 0 {
                return false;
            }
            if r.base != kNoLabel && self.label_pos_[r.base as usize] < 0 {
                return false;
            }
            let value = self.label_pos_[r.label as usize] as i64
                - if r.base != kNoLabel {
                    self.label_pos_[r.base as usize] as i64
                } else {
                    r.offset as i64 + r.end as i64
                };
            if (r.size == 1 && !fits_i8(value)) || (r.size == 2 && value != i64::from(value as i16))
            {
                return false;
            }
            for k in 0..u32::from(r.size) {
                self.code()[r.offset.wrapping_add(k) as usize] = ((value as u64) >> (8 * k)) as u8;
            }
            i += 1;
        }
        self.label_refs_.clear();
        true
    }
    pub fn record_label_references(
        &self,
        output: &mut Vec<CodeLabelReference>,
    ) -> Result<bool, BadAlloc> {
        for reference in &self.label_refs_ {
            if !self.bound(reference.label)
                || (reference.base != kNoLabel && !self.bound(reference.base))
            {
                return Ok(false);
            }
            let base = if reference.base == kNoLabel {
                reference.offset.wrapping_add(u32::from(reference.end))
            } else {
                self.label_position(reference.base) as u32
            };
            vector::push(
                output,
                CodeLabelReference {
                    offset: reference.offset,
                    base,
                    target: self.label_position(reference.label) as u32,
                    size: reference.size,
                },
            )?;
        }
        Ok(true)
    }

    pub fn imm(&mut self, value: i64, bytes: u32) -> Result<(), BadAlloc> {
        for k in 0..bytes {
            crate::compat::cpp_try!(vector::push(self.code(), ((value as u64) >> (8 * k)) as u8,));
        }
        Ok(())
    }
    pub fn symbol_immediate(
        &mut self,
        target: u32,
        addend: i64,
        bytes: u8,
        sign_extended: bool,
        subtrahend: u32,
    ) -> Result<(), BadAlloc> {
        let fixup = CodeFixup {
            offset: self.size(),
            target,
            addend,
            subtrahend,
            end: bytes,
            absolute: true,
            branch: false,
            kind: if sign_extended {
                FixupKind::SignedAddress
            } else {
                FixupKind::Address
            },
        };
        crate::compat::cpp_try!(vector::push(&mut self.fixups_, fixup));
        self.imm(0, u32::from(bytes))
    }
    fn displacement32(&mut self, rm: &RM) -> Result<(), BadAlloc> {
        if rm.absolute_symbol {
            self.symbol_immediate(rm.symbol, rm.disp, 4, !rm.address32, rm.subtrahend)
        } else {
            self.imm(rm.disp, 4)
        }
    }
    fn memory16(&mut self, reg_field: u32, rm: &RM) -> Result<(), Error> {
        let mut base = rm.base;
        let mut index = rm.index;
        if base == RSI || base == RDI {
            std::mem::swap(&mut base, &mut index);
        }
        let absolute = base == kNoReg && index == kNoReg;
        let mut field = 6;
        if (base == RBX || base == RBP) && (index == RSI || index == RDI) {
            field = (if base == RBP { 2 } else { 0 }) + u32::from(index == RDI);
        } else if base == kNoReg && (index == RSI || index == RDI) {
            field = if index == RSI { 4 } else { 5 };
        } else if base == RBX && index == kNoReg {
            field = 7;
        } else if !absolute && (base != RBP || index != kNoReg) {
            return Err(BackendError::from_cstr(
                c"unsupported 16-bit address register combination",
            )?
            .into());
        }
        if rm.scale != 1 || rm.ip_relative || rm.label != kNoLabel {
            return Err(BackendError::from_cstr(c"unsupported 16-bit memory operand")?.into());
        }
        let mode = if absolute || (!rm.absolute_symbol && rm.disp == 0 && field != 6) {
            0
        } else if !rm.absolute_symbol && fits_i8(rm.disp) {
            1
        } else {
            2
        };
        self.byte(((mode << 6) | reg_field | field) as u8)?;
        if rm.absolute_symbol {
            self.symbol_immediate(rm.symbol, rm.disp, 2, false, rm.subtrahend)?;
        } else if mode != 0 || absolute {
            self.imm(rm.disp, if mode == 1 { 1 } else { 2 })?;
        }
        Ok(())
    }
    pub fn op(
        &mut self,
        prefix: u8,
        rex_w: bool,
        (opcode, opcode_bytes): (u32, u32),
        reg: u32,
        rm: &RM,
        (byte_regs, imm_bytes): (bool, u32),
    ) -> Result<(), Error> {
        if self.word_mode_ != 64 {
            return self.op_legacy(
                prefix,
                (opcode, opcode_bytes),
                reg,
                rm,
                byte_regs,
                imm_bytes,
            );
        }
        self.op_bytes(
            prefix,
            rex_w,
            (opcode, opcode_bytes),
            reg,
            rm,
            (byte_regs, imm_bytes),
        )
    }
    fn op_legacy(
        &mut self,
        mut prefix: u8,
        (opcode, opcode_bytes): (u32, u32),
        reg: u32,
        rm: &RM,
        byte_regs: bool,
        imm_bytes: u32,
    ) -> Result<(), Error> {
        let mut address = *rm;
        if reg >= 8
            || (rm.is_reg && rm.reg >= 8)
            || (!rm.is_reg
                && ((rm.base != kNoReg && rm.base >= 8) || (rm.index != kNoReg && rm.index >= 8)))
        {
            let mut message = decimal::unsigned(u64::from(opcode))?;
            message.insert_prefix(b"register unavailable in i386 code (opcode ")?;
            message.append(b", registers ")?;
            message.append(decimal::unsigned(u64::from(reg))?.as_bytes())?;
            message.append(b"/")?;
            message.append(decimal::unsigned(u64::from(rm.reg))?.as_bytes())?;
            message.append(b", address ")?;
            message.append(decimal::unsigned(u64::from(rm.base))?.as_bytes())?;
            message.append(b"/")?;
            message.append(decimal::unsigned(u64::from(rm.index))?.as_bytes())?;
            message.append(b")")?;
            return Err(BackendError::from_string(message.as_bytes())?.into());
        }
        let byte_field = byte_regs
            && opcode_bytes == 1
            && (matches!(opcode, 0x88 | 0x8a | 0x84 | 0x86)
                || (opcode < 0x40 && matches!(opcode & 7, 0 | 2)));
        let byte_escape = byte_regs && opcode_bytes == 2 && matches!(opcode, 0x0fb0 | 0x0fc0);
        if (byte_regs && rm.is_reg && rm.reg >= 4) || ((byte_field || byte_escape) && reg >= 4) {
            let mut message = decimal::unsigned(u64::from(opcode))?;
            message.insert_prefix(b"byte operand requires an i386 byte register (opcode ")?;
            message.append(b", registers ")?;
            message.append(decimal::unsigned(u64::from(reg))?.as_bytes())?;
            message.append(b"/")?;
            message.append(decimal::unsigned(u64::from(rm.reg))?.as_bytes())?;
            message.append(b")")?;
            return Err(BackendError::from_string(message.as_bytes())?.into());
        }
        if rm.label != kNoLabel {
            return Err(BackendError::from_cstr(
                c"i386 cannot encode an instruction-pointer-relative address",
            )?
            .into());
        }
        if !rm.is_reg {
            address.ip_relative = false;
            address.absolute_symbol = rm.symbol != kNoLabel;
            // A successful real-mode BP access selects the same byte in either
            // address size. LEA still computes the full 32-bit offset.
            let frame =
                rm.base == RBP && rm.disp >= i64::from(i16::MIN) && rm.disp <= i64::from(i16::MAX);
            let absolute = rm.base == kNoReg
                && (address.absolute_symbol || (rm.disp >= 0 && rm.disp <= i64::from(u16::MAX)));
            if self.word_mode_ == 16 && opcode != 0x8d && rm.index == kNoReg && (frame || absolute)
            {
                address.address16 = true;
            }
            address.address32 = !address.address16;
            if self.word_mode_ == 16 && address.address32 {
                self.byte(0x67)?;
            }
        }
        if self.word_mode_ == 16 {
            let extends_byte = opcode == 0x0fb6 || opcode == 0x0fbe;
            if prefix == 0x66 {
                prefix = 0;
            } else if !byte_regs || extends_byte {
                self.word_prefix()?;
            }
        }
        self.op_bytes(
            prefix,
            false,
            (opcode, opcode_bytes),
            reg,
            &address,
            (false, imm_bytes),
        )
    }
    fn exchange_word(&mut self, a: Reg, b: Reg) -> Result<(), Error> {
        if a == RAX || b == RAX {
            self.op_plus(0, false, 0x90, if a == RAX { b } else { a })
        } else {
            self.op(0, false, (0x87, 1), u32::from(a), &RM::r(b), (false, 0))
        }
    }
    fn byte_operation(
        &mut self,
        opcode: u8,
        mut reg: u32,
        mut operand: RM,
        register_field: bool,
        (immediate, imm_bytes): (i64, u32),
        uses_cl: bool,
    ) -> Result<(), Error> {
        let mut originals = [0; 2];
        let mut replacements = [0; 2];
        let mut swaps = 0;
        if self.word_mode_ < 64 {
            // Exchange an otherwise unencodable byte operand, then restore
            // the original registers without changing the operation's flags.
            let mut busy = if uses_cl { 1u32 << RCX } else { 0 };
            for r in RAX..=RBX {
                if operand.uses(r) || (register_field && u32::from(r) == reg) {
                    busy |= 1 << r;
                }
            }
            let mut borrow = |original: Reg| -> Result<Reg, Error> {
                for i in 0..swaps {
                    if originals[i] == original {
                        return Ok(replacements[i]);
                    }
                }
                let available = 0xf & !busy;
                if available == 0 || original == RSP {
                    return Err(
                        BackendError::from_cstr(c"cannot assign an i386 byte operand")?.into(),
                    );
                }
                let low = available.trailing_zeros() as Reg;
                originals[swaps] = original;
                replacements[swaps] = low;
                swaps += 1;
                busy |= 1 << low;
                self.exchange_word(low, original)?;
                Ok(low)
            };
            if register_field && reg >= 4 {
                let high = reg as Reg;
                reg = u32::from(borrow(high)?);
                if operand.base == high {
                    operand.base = reg as Reg;
                }
                if operand.index == high {
                    operand.index = reg as Reg;
                }
            }
            if operand.is_reg && operand.reg >= 4 {
                operand.reg = borrow(operand.reg)?;
            }
        }
        self.op(
            0,
            false,
            (u32::from(opcode), 1),
            reg,
            &operand,
            (true, imm_bytes),
        )?;
        if imm_bytes != 0 {
            self.imm(immediate, imm_bytes)?;
        }
        while swaps > 0 {
            swaps -= 1;
            self.exchange_word(replacements[swaps], originals[swaps])?;
        }
        Ok(())
    }
    #[inline(always)]
    fn op_bytes(
        &mut self,
        prefix: u8,
        rex_w: bool,
        (opcode, opcode_bytes): (u32, u32),
        reg: u32,
        rm: &RM,
        (byte_regs, imm_bytes): (bool, u32),
    ) -> Result<(), Error> {
        if prefix != 0 {
            crate::compat::cpp_try!(self.byte(prefix));
        }
        let mut rex = (0x40 | if rex_w { 8 } else { 0 } | if reg & 8 != 0 { 4 } else { 0 }) as u8;
        let mut force = false;
        if rm.is_reg {
            if rm.reg & 8 != 0 {
                rex |= 1;
            }
            if byte_regs && (rm.reg & 15) >= 4 && (rm.reg & 15) <= 7 && rm.reg < 16 {
                force = true;
            }
        } else {
            if rm.base != kNoReg && rm.base & 8 != 0 {
                rex |= 1;
            }
            if rm.index != kNoReg && rm.index & 8 != 0 {
                rex |= 2;
            }
        }
        let byte_reg_field = byte_regs
            && ((opcode_bytes == 1
                && (opcode == 0x88
                    || opcode == 0x8a
                    || opcode == 0x84
                    || opcode == 0x86
                    || (opcode < 0x40 && ((opcode & 7) == 0 || (opcode & 7) == 2))))
                || (opcode_bytes == 2 && (opcode == 0x0fb0 || opcode == 0x0fc0)));
        if byte_reg_field && (reg & 15) >= 4 && (reg & 15) <= 7 && reg < 16 {
            force = true;
        }
        if rex != 0x40 || force {
            crate::compat::cpp_try!(self.byte(rex));
        }
        let mut k = opcode_bytes;
        while k > 0 {
            k -= 1;
            crate::compat::cpp_try!(self.byte((opcode >> (8 * k)) as u8));
        }
        self.register_or_memory(reg, rm, imm_bytes)
    }
    /// The bytes after an opcode that name register `reg` and operand `rm`,
    /// before an immediate of `imm_bytes`.
    #[inline(always)]
    fn register_or_memory(&mut self, reg: u32, rm: &RM, imm_bytes: u32) -> Result<(), Error> {
        let r = (reg & 7) << 3;
        if rm.is_reg {
            crate::compat::cpp_try!(self.byte((0xc0 | r | (rm.reg as u32 & 7)) as u8));
            return Ok(());
        }
        if rm.address16 {
            return self.memory16(r, rm);
        }
        if rm.ip_relative || rm.label != kNoLabel {
            crate::compat::cpp_try!(self.byte((0x05 | r) as u8));
            if rm.symbol != 0xffff_ffff {
                let fixup = CodeFixup {
                    offset: self.size(),
                    target: rm.symbol,
                    addend: rm.disp,
                    subtrahend: u32::MAX,
                    end: 4u32.wrapping_add(imm_bytes) as u8,
                    absolute: false,
                    branch: false,
                    kind: FixupKind::Address,
                };
                crate::compat::cpp_try!(vector::push(&mut self.fixups_, fixup));
                crate::compat::cpp_try!(self.imm(0, 4));
            } else if rm.label != kNoLabel {
                let r = LabelRef {
                    offset: self.size(),
                    label: rm.label,
                    size: 4,
                    end: 4u32.wrapping_add(imm_bytes) as u8,
                    base: kNoLabel,
                };
                crate::compat::cpp_try!(vector::push(&mut self.label_refs_, r));
                crate::compat::cpp_try!(self.imm(rm.disp, 4));
            } else {
                crate::compat::cpp_try!(self.imm(rm.disp, 4));
            }
            return Ok(());
        }
        if rm.base == kNoReg {
            crate::compat::cpp_try!(self.byte((0x04 | r) as u8));
            let index = if rm.index == kNoReg { 4 } else { rm.index & 7 };
            crate::compat::cpp_try!(
                self.byte(((scale_bits(rm.scale) << 6) | ((index as u32) << 3) | 5) as u8)
            );
            crate::compat::cpp_try!(self.displacement32(rm));
            return Ok(());
        }
        let base = rm.base as u32 & 7;
        let mut mode = 2;
        if !rm.absolute_symbol {
            if rm.disp == 0 && base != 5 {
                mode = 0;
            } else if fits_i8(rm.disp) {
                mode = 1;
            }
        }
        if rm.index != kNoReg || base == 4 {
            crate::compat::cpp_try!(self.byte(((mode << 6) | r | 4) as u8));
            let index = if rm.index == kNoReg { 4 } else { rm.index & 7 };
            crate::compat::cpp_try!(
                self.byte(((scale_bits(rm.scale) << 6) | ((index as u32) << 3) | base) as u8)
            );
        } else {
            crate::compat::cpp_try!(self.byte(((mode << 6) | r | base) as u8));
        }
        if mode == 1 {
            crate::compat::cpp_try!(self.imm(rm.disp, 1));
        } else if mode == 2 {
            crate::compat::cpp_try!(self.displacement32(rm));
        }
        Ok(())
    }
    /// A VEX instruction of the `0f38` opcodes with prefix `66` over xmm
    /// registers `reg` and `second` and operand `rm`.
    pub fn vex_0f38(
        &mut self,
        opcode: u8,
        wide: bool,
        reg: Reg,
        second: Reg,
        rm: &RM,
    ) -> Result<(), Error> {
        let extended = |r: Reg| r != kNoReg && r & 8 != 0;
        let (index, base) = if rm.is_reg {
            (false, extended(rm.reg))
        } else {
            (extended(rm.index), extended(rm.base))
        };
        // The register extension bits are stored inverted.
        let field = |set: bool, bit: u8| if set { 0 } else { bit };
        self.byte(0xc4)?;
        self.byte(field(extended(reg), 0x80) | field(index, 0x40) | field(base, 0x20) | 2)?;
        self.byte((u8::from(wide) << 7) | ((!second & 15) << 3) | 1)?;
        self.byte(opcode)?;
        self.register_or_memory(u32::from(reg), rm, 0)
    }
    pub fn op_plus(
        &mut self,
        mut prefix: u8,
        mut rex_w: bool,
        opcode: u8,
        reg: Reg,
    ) -> Result<(), Error> {
        if self.word_mode_ < 64 {
            if reg >= 8 {
                let mut message = decimal::unsigned(u64::from(opcode))?;
                message.insert_prefix(b"register unavailable in i386 code (opcode ")?;
                message.append(b")")?;
                return Err(BackendError::from_string(message.as_bytes())?.into());
            }
            rex_w = false;
            if self.word_mode_ == 16 {
                prefix = if prefix == 0x66 { 0 } else { 0x66 };
            }
        }
        if prefix != 0 {
            crate::compat::cpp_try!(self.byte(prefix));
        }
        if rex_w || reg & 8 != 0 {
            crate::compat::cpp_try!(
                self.byte(0x40 | if rex_w { 8 } else { 0 } | if reg & 8 != 0 { 1 } else { 0 })
            );
        }
        self.byte(opcode.wrapping_add(reg & 7))?;
        Ok(())
    }
    pub fn bswap(&mut self, reg: Reg, wide: bool) -> Result<(), BadAlloc> {
        if self.word_mode_ < 64 {
            self.word_prefix()?;
        } else if wide || reg & 8 != 0 {
            crate::compat::cpp_try!(
                self.byte(0x40 | if wide { 8 } else { 0 } | if reg & 8 != 0 { 1 } else { 0 })
            );
        }
        crate::compat::cpp_try!(self.byte(0x0f));
        self.byte(0xc8 + (reg & 7))
    }
    pub fn mov_rr(&mut self, dst: Reg, src: Reg) -> Result<(), Error> {
        if dst != src {
            crate::compat::cpp_try!(self.op(
                0,
                true,
                (0x8b, 1),
                dst as u32,
                &RM::r(src),
                (false, 0),
            ));
        }
        Ok(())
    }
    pub fn mov_ri(&mut self, dst: Reg, value: i64) -> Result<(), Error> {
        if value == 0 {
            crate::compat::cpp_try!(self.op(
                0,
                false,
                (0x33, 1),
                dst as u32,
                &RM::r(dst),
                (false, 0),
            ));
        } else if self.word_mode_ == 16 && dst != RSP && fits_i8(i64::from(value as i32)) {
            self.word_prefix()?;
            self.byte(0x6a)?;
            self.imm(value, 1)?;
            self.pop(dst)?;
        } else if self.word_mode_ < 64 || (value > 0 && value <= 0xffff_ffff) {
            crate::compat::cpp_try!(self.op_plus(0, false, 0xb8, dst));
            crate::compat::cpp_try!(self.imm(value, 4));
        } else if fits_i32(value) {
            crate::compat::cpp_try!(self.op(0, true, (0xc7, 1), 0, &RM::r(dst), (false, 4)));
            crate::compat::cpp_try!(self.imm(value, 4));
        } else {
            crate::compat::cpp_try!(self.op_plus(0, true, 0xb8, dst));
            crate::compat::cpp_try!(self.imm(value, 8));
        }
        Ok(())
    }
    pub fn mov_load(&mut self, dst: Reg, src: &RM, bytes: u32, sign: bool) -> Result<(), Error> {
        let bytes = self.word_width(bytes);
        if self.word_mode_ < 64 && bytes == 1 && src.is_reg && src.reg >= 4 {
            let temporary = if dst == RAX { RCX } else { RAX };
            if src.reg == dst {
                self.push(temporary)?;
                self.mov_rr(temporary, src.reg)?;
                self.mov_load(dst, &RM::r(temporary), bytes, sign)?;
                self.pop(temporary)?;
            } else {
                self.op(0, false, (0x87, 1), u32::from(temporary), src, (false, 0))?;
                self.mov_load(dst, &RM::r(temporary), bytes, sign)?;
                self.op(0, false, (0x87, 1), u32::from(temporary), src, (false, 0))?;
            }
            return Ok(());
        }
        match bytes {
            1 => crate::compat::cpp_try!(self.op(
                0,
                sign,
                (if sign { 0x0fbe } else { 0x0fb6 }, 2),
                dst as u32,
                src,
                (true, 0),
            )),
            2 => crate::compat::cpp_try!(self.op(
                0,
                sign,
                (if sign { 0x0fbf } else { 0x0fb7 }, 2),
                dst as u32,
                src,
                (false, 0),
            )),
            4 => {
                if sign && self.word_mode_ == 64 {
                    crate::compat::cpp_try!(self.op(
                        0,
                        true,
                        (0x63, 1),
                        dst as u32,
                        src,
                        (false, 0)
                    ));
                } else {
                    crate::compat::cpp_try!(self.op(
                        0,
                        false,
                        (0x8b, 1),
                        dst as u32,
                        src,
                        (false, 0)
                    ));
                }
            }
            _ => crate::compat::cpp_try!(self.op(0, true, (0x8b, 1), dst as u32, src, (false, 0))),
        }
        Ok(())
    }
    pub fn mov_store(&mut self, dst: &RM, src: Reg, bytes: u32) -> Result<(), Error> {
        let bytes = self.word_width(bytes);
        if self.word_mode_ < 64 && bytes == 1 && src >= 4 {
            let temporary = if !dst.uses(RAX) {
                RAX
            } else if !dst.uses(RCX) {
                RCX
            } else {
                RDX
            };
            if dst.uses(src) {
                self.push(temporary)?;
                self.mov_rr(temporary, src)?;
                let address = if dst.base == RSP {
                    dst.displaced(4)
                } else {
                    *dst
                };
                self.mov_store(&address, temporary, 1)?;
                self.pop(temporary)?;
            } else {
                self.op(
                    0,
                    false,
                    (0x87, 1),
                    u32::from(temporary),
                    &RM::r(src),
                    (false, 0),
                )?;
                self.mov_store(dst, temporary, 1)?;
                self.op(
                    0,
                    false,
                    (0x87, 1),
                    u32::from(temporary),
                    &RM::r(src),
                    (false, 0),
                )?;
            }
            return Ok(());
        }
        match bytes {
            1 => crate::compat::cpp_try!(self.op(0, false, (0x88, 1), src as u32, dst, (true, 0))),
            2 => crate::compat::cpp_try!(self.op(
                0x66,
                false,
                (0x89, 1),
                src as u32,
                dst,
                (false, 0)
            )),
            4 => crate::compat::cpp_try!(self.op(0, false, (0x89, 1), src as u32, dst, (false, 0))),
            _ => crate::compat::cpp_try!(self.op(0, true, (0x89, 1), src as u32, dst, (false, 0))),
        }
        Ok(())
    }
    pub fn mov_store_imm(&mut self, dst: &RM, value: i64, bytes: u32) -> Result<(), Error> {
        let bytes = self.word_width(bytes);
        match bytes {
            1 => {
                crate::compat::cpp_try!(self.op(0, false, (0xc6, 1), 0, dst, (true, 1)));
                crate::compat::cpp_try!(self.imm(value, 1));
            }
            2 => {
                crate::compat::cpp_try!(self.op(0x66, false, (0xc7, 1), 0, dst, (false, 2)));
                crate::compat::cpp_try!(self.imm(value, 2));
            }
            4 => {
                crate::compat::cpp_try!(self.op(0, false, (0xc7, 1), 0, dst, (false, 4)));
                crate::compat::cpp_try!(self.imm(value, 4));
            }
            _ => {
                crate::compat::cpp_try!(self.op(0, true, (0xc7, 1), 0, dst, (false, 4)));
                crate::compat::cpp_try!(self.imm(value, 4));
            }
        }
        Ok(())
    }
    pub fn lea(&mut self, dst: Reg, src: &RM) -> Result<(), Error> {
        self.op(0, true, (0x8d, 1), dst as u32, src, (false, 0))
    }
    pub fn mov_got(&mut self, dst: Reg, symbol: u32) -> Result<(), Error> {
        crate::compat::cpp_try!(self.op(
            0,
            true,
            (0x8b, 1),
            dst as u32,
            &RM::rip(symbol, 0),
            (false, 0),
        ));
        self.fixups_.last_mut().unwrap().kind = FixupKind::Got;
        Ok(())
    }
    pub fn i386_got(&mut self, dst: Reg, table: u32) -> Result<(), Error> {
        let next = self.new_label()?;
        self.call_label(next)?;
        self.bind(next);
        let pc = self.size();
        self.pop(dst)?;
        self.op(0, false, (0x81, 1), 0, &RM::r(dst), (false, 4))?;
        self.symbol_immediate(
            table,
            i64::from(self.size().wrapping_sub(pc)),
            4,
            false,
            kNoLabel,
        )?;
        self.fixups_.last_mut().unwrap().kind = FixupKind::I386GotPc;
        Ok(())
    }
    pub fn i386_address(
        &mut self,
        dst: Reg,
        symbol: u32,
        addend: i32,
        table: u32,
    ) -> Result<(), Error> {
        if table != kNoLabel {
            self.i386_got(dst, table)?;
            let mut entry = RM::m(dst, 0, kNoReg, 1);
            entry.symbol = symbol;
            self.mov_load(dst, &entry, 4, false)?;
            self.fixups_.last_mut().unwrap().kind = FixupKind::I386Got;
            if addend != 0 {
                self.lea(dst, &RM::m(dst, addend, kNoReg, 1))?;
            }
            return Ok(());
        }
        let next = self.new_label()?;
        self.call_label(next)?;
        self.bind(next);
        let pc = self.size();
        self.pop(dst)?;
        let mut address = RM::m(dst, addend, kNoReg, 1);
        address.symbol = symbol;
        self.lea(dst, &address)?;
        let fixup = self.fixups_.last_mut().unwrap();
        fixup.addend = fixup
            .addend
            .wrapping_add(i64::from(fixup.offset.wrapping_sub(pc)));
        fixup.absolute = false;
        fixup.end = 0;
        Ok(())
    }
    pub fn tls_local_exec(&mut self, dst: Reg, symbol: u32, addend: i32) -> Result<(), Error> {
        crate::compat::cpp_try!(self.op(
            0x64,
            true,
            (0x8b, 1),
            dst as u32,
            &RM::m(kNoReg, 0, kNoReg, 1),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.op(0, true, (0x81, 1), 0, &RM::r(dst), (false, 4)));
        let fixup = CodeFixup {
            offset: self.size(),
            target: symbol,
            addend: i64::from(addend),
            subtrahend: u32::MAX,
            end: 4,
            absolute: false,
            branch: false,
            kind: FixupKind::TpOff,
        };
        crate::compat::cpp_try!(vector::push(&mut self.fixups_, fixup));
        self.imm(0, 4)?;
        Ok(())
    }
    pub fn tls_initial_exec(&mut self, dst: Reg, symbol: u32) -> Result<(), Error> {
        crate::compat::cpp_try!(self.op(
            0,
            true,
            (0x8b, 1),
            dst as u32,
            &RM::rip(symbol, 0),
            (false, 0),
        ));
        self.fixups_.last_mut().unwrap().kind = FixupKind::GotTpOff;
        self.op(
            0x64,
            true,
            (0x03, 1),
            dst as u32,
            &RM::m(kNoReg, 0, kNoReg, 1),
            (false, 0),
        )
    }
    /// `dst` becomes `symbol`'s address in the thread. The descriptor's
    /// resolver takes it and answers in `rax`, and keeps every other
    /// register; a linker that knows the distance from the thread pointer
    /// writes it over the first two instructions, which it finds by their
    /// relocations.
    pub fn tls_descriptor(&mut self, dst: Reg, symbol: u32) -> Result<(), Error> {
        self.mov_rr(dst, RAX)?;
        let descriptor = RM::rip(symbol, 0);
        self.op(0, true, (0x8d, 1), RAX as u32, &descriptor, (false, 0))?;
        self.fixups_.last_mut().unwrap().kind = FixupKind::TlsDesc;
        let mut call = *self.fixups_.last().unwrap();
        (call.offset, call.end, call.kind) = (self.size(), 0, FixupKind::TlsDescCall);
        vector::push(&mut self.fixups_, call)?;
        let resolver = RM::m(RAX, 0, kNoReg, 1);
        self.op(0, false, (0xff, 1), 2, &resolver, (false, 0))?;
        let thread = RM::m(kNoReg, 0, kNoReg, 1);
        self.op(0x64, true, (0x03, 1), RAX as u32, &thread, (false, 0))?;
        if dst != RAX {
            self.op(0, true, (0x87, 1), dst as u32, &RM::r(RAX), (false, 0))?;
        }
        Ok(())
    }
    pub fn mov_tlv(&mut self, dst: Reg, symbol: u32) -> Result<(), Error> {
        crate::compat::cpp_try!(self.op(
            0,
            true,
            (0x8b, 1),
            dst as u32,
            &RM::rip(symbol, 0),
            (false, 0),
        ));
        self.fixups_.last_mut().unwrap().kind = FixupKind::Tlv;
        Ok(())
    }
    pub fn alu_rr(&mut self, digit: u32, dst: Reg, src: &RM, bytes: u32) -> Result<(), Error> {
        if src.is_reg {
            crate::compat::cpp_try!(self.alu_mr(digit, &RM::r(dst), src.reg, bytes));
            return Ok(());
        }
        if bytes == 1 {
            self.byte_operation(
                digit.wrapping_mul(8).wrapping_add(2) as u8,
                u32::from(dst),
                *src,
                true,
                (0, 0),
                false,
            )?;
        } else {
            crate::compat::cpp_try!(self.op(
                if bytes == 2 { 0x66 } else { 0 },
                bytes == 8,
                (digit.wrapping_mul(8).wrapping_add(3), 1),
                dst as u32,
                src,
                (false, 0),
            ));
        }
        Ok(())
    }
    pub fn alu_mr(&mut self, digit: u32, dst: &RM, src: Reg, bytes: u32) -> Result<(), Error> {
        if bytes == 1 {
            self.byte_operation(
                digit.wrapping_mul(8) as u8,
                u32::from(src),
                *dst,
                true,
                (0, 0),
                false,
            )?;
        } else {
            crate::compat::cpp_try!(self.op(
                if bytes == 2 { 0x66 } else { 0 },
                bytes == 8,
                (digit.wrapping_mul(8).wrapping_add(1), 1),
                src as u32,
                dst,
                (false, 0),
            ));
        }
        Ok(())
    }
    pub fn alu_ri(
        &mut self,
        digit: u32,
        dst: &RM,
        mut value: i64,
        bytes: u32,
    ) -> Result<(), Error> {
        let bytes = self.word_width(bytes);
        if bytes == 4 {
            value = value as i32 as i64;
        } else if bytes == 2 {
            value = value as i16 as i64;
        }
        if dst.is_reg && dst.reg == RAX && (bytes == 1 || !fits_i8(value)) {
            if (bytes == 2 && self.word_mode_ != 16) || (bytes == 4 && self.word_mode_ == 16) {
                crate::compat::cpp_try!(self.byte(0x66));
            } else if bytes == 8 {
                crate::compat::cpp_try!(self.byte(0x48));
            }
            crate::compat::cpp_try!(self.byte(digit.wrapping_mul(8).wrapping_add(if bytes == 1 {
                4
            } else {
                5
            }) as u8));
            crate::compat::cpp_try!(self.imm(
                value,
                if bytes == 1 {
                    1
                } else if bytes == 2 {
                    2
                } else {
                    4
                }
            ));
            return Ok(());
        }
        if bytes == 1 {
            self.byte_operation(0x80, digit, *dst, false, (value, 1), false)?;
        } else if fits_i8(value) {
            crate::compat::cpp_try!(self.op(
                if bytes == 2 { 0x66 } else { 0 },
                bytes == 8,
                (0x83, 1),
                digit,
                dst,
                (false, 1),
            ));
            crate::compat::cpp_try!(self.imm(value, 1));
        } else {
            let n = if bytes == 2 { 2 } else { 4 };
            crate::compat::cpp_try!(self.op(
                if bytes == 2 { 0x66 } else { 0 },
                bytes == 8,
                (0x81, 1),
                digit,
                dst,
                (false, n),
            ));
            crate::compat::cpp_try!(self.imm(value, n));
        }
        Ok(())
    }
    pub fn test_rr(&mut self, dst: &RM, src: Reg, bytes: u32) -> Result<(), Error> {
        if bytes == 1 {
            self.byte_operation(0x84, u32::from(src), *dst, true, (0, 0), false)
        } else {
            self.op(
                if bytes == 2 { 0x66 } else { 0 },
                bytes == 8,
                (0x85, 1),
                u32::from(src),
                dst,
                (false, 0),
            )
        }
    }
    pub fn test_ri(&mut self, dst: &RM, value: i64, bytes: u32) -> Result<(), Error> {
        let bytes = self.word_width(bytes);
        let n = if bytes == 1 {
            1
        } else if bytes == 2 {
            2
        } else {
            4
        };
        if bytes == 1 && !(dst.is_reg && dst.reg == RAX) {
            return self.byte_operation(0xf6, 0, *dst, false, (value, n), false);
        }
        if dst.is_reg && dst.reg == RAX {
            if (bytes == 2 && self.word_mode_ != 16) || (bytes == 4 && self.word_mode_ == 16) {
                crate::compat::cpp_try!(self.byte(0x66));
            } else if bytes == 8 {
                crate::compat::cpp_try!(self.byte(0x48));
            }
            crate::compat::cpp_try!(self.byte(if bytes == 1 { 0xa8 } else { 0xa9 }));
        } else {
            crate::compat::cpp_try!(self.op(
                if bytes == 2 { 0x66 } else { 0 },
                bytes == 8,
                (if bytes == 1 { 0xf6 } else { 0xf7 }, 1),
                0,
                dst,
                (bytes == 1, n)
            ));
        }
        self.imm(value, n)?;
        Ok(())
    }
    pub fn shift_ri(&mut self, digit: u32, dst: &RM, count: u32, bytes: u32) -> Result<(), Error> {
        if bytes == 1 {
            if count == 1 {
                return self.byte_operation(0xd0, digit, *dst, false, (0, 0), false);
            }
            return self.byte_operation(0xc0, digit, *dst, false, (i64::from(count), 1), false);
        }
        let prefix = if bytes == 2 { 0x66 } else { 0 };
        if count == 1 {
            crate::compat::cpp_try!(
                self.op(prefix, bytes == 8, (0xd1, 1), digit, dst, (false, 0),)
            );
        } else {
            crate::compat::cpp_try!(
                self.op(prefix, bytes == 8, (0xc1, 1), digit, dst, (false, 1),)
            );
            crate::compat::cpp_try!(self.imm(count as i64, 1));
        }
        Ok(())
    }
    pub fn shift_cl(&mut self, digit: u32, dst: &RM, bytes: u32) -> Result<(), Error> {
        if bytes == 1 {
            return self.byte_operation(0xd2, digit, *dst, false, (0, 0), true);
        }
        self.op(
            if bytes == 2 { 0x66 } else { 0 },
            bytes == 8,
            (0xd3, 1),
            digit,
            dst,
            (false, 0),
        )
    }
    pub fn unary(&mut self, digit: u32, dst: &RM, bytes: u32) -> Result<(), Error> {
        if bytes == 1 {
            return self.byte_operation(0xf6, digit, *dst, false, (0, 0), false);
        }
        self.op(
            if bytes == 2 { 0x66 } else { 0 },
            bytes == 8,
            (0xf7, 1),
            digit,
            dst,
            (false, 0),
        )
    }
    pub fn step(&mut self, dst: &RM, down: bool, bytes: u32) -> Result<(), Error> {
        if bytes == 1 {
            return self.byte_operation(0xfe, u32::from(down), *dst, false, (0, 0), false);
        }
        self.op(
            if bytes == 2 { 0x66 } else { 0 },
            bytes == 8,
            (0xff, 1),
            if down { 1 } else { 0 },
            dst,
            (false, 0),
        )
    }
    pub fn imul_rr(&mut self, dst: Reg, src: &RM, bytes: u32) -> Result<(), Error> {
        self.op(
            if bytes == 2 { 0x66 } else { 0 },
            bytes == 8,
            (0x0faf, 2),
            dst as u32,
            src,
            (false, 0),
        )
    }
    pub fn imul_rri(&mut self, dst: Reg, src: &RM, value: i32, bytes: u32) -> Result<(), Error> {
        let prefix = if bytes == 2 { 0x66 } else { 0 };
        if fits_i8(value as i64) {
            crate::compat::cpp_try!(self.op(
                prefix,
                bytes == 8,
                (0x6b, 1),
                dst as u32,
                src,
                (false, 1),
            ));
            crate::compat::cpp_try!(self.imm(value as i64, 1));
        } else {
            let n = if bytes == 2 { 2 } else { 4 };
            crate::compat::cpp_try!(self.op(
                prefix,
                bytes == 8,
                (0x69, 1),
                dst as u32,
                src,
                (false, n),
            ));
            crate::compat::cpp_try!(self.imm(value as i64, n));
        }
        Ok(())
    }
    pub fn setcc(&mut self, cond: Cond, dst: Reg) -> Result<(), Error> {
        if self.word_mode_ < 64 && dst >= 4 {
            self.op(0, false, (0x87, 1), u32::from(RAX), &RM::r(dst), (false, 0))?;
            self.setcc(cond, RAX)?;
            self.op(0, false, (0x87, 1), u32::from(RAX), &RM::r(dst), (false, 0))?;
            return Ok(());
        }
        self.op(
            0,
            false,
            (0x0f90 + cond.0 as u32, 2),
            0,
            &RM::r(dst),
            (true, 0),
        )
    }
    pub fn movzx_rr8(&mut self, dst: Reg, src: Reg) -> Result<(), Error> {
        if self.word_mode_ < 64 {
            return self.mov_load(dst, &RM::r(src), 1, false);
        }
        self.op(0, false, (0x0fb6, 2), dst as u32, &RM::r(src), (true, 0))
    }
    pub fn jcc(&mut self, cond: Cond, label: u32) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0x0f)?;
        self.byte(0x80 + cond.0)?;
        self.relative_label(label, 4)
    }
    pub fn jmp(&mut self, label: u32) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0xe9)?;
        self.relative_label(label, 4)
    }
    pub fn jmp_short(&mut self, label: u32) -> Result<(), BadAlloc> {
        self.branch_short(0xeb, label)
    }
    pub fn jcc_short(&mut self, cond: Cond, label: u32) -> Result<(), BadAlloc> {
        self.branch_short(0x70 + cond.0, label)
    }
    pub fn branch_short(&mut self, opcode: u8, label: u32) -> Result<(), BadAlloc> {
        self.byte(opcode)?;
        self.relative_label(label, 1)
    }
    pub fn call_label(&mut self, label: u32) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0xe8)?;
        self.relative_label(label, 4)
    }
    pub fn relative_label(&mut self, label: u32, bytes: u8) -> Result<(), BadAlloc> {
        let reference = LabelRef {
            offset: self.size(),
            label,
            size: bytes,
            end: bytes,
            base: kNoLabel,
        };
        vector::push(&mut self.label_refs_, reference)?;
        self.imm(0, u32::from(bytes))
    }
    pub fn call_symbol(&mut self, symbol: u32) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0xe8)?;
        self.relative_symbol(symbol, 4)
    }
    pub fn relative_symbol(&mut self, symbol: u32, bytes: u8) -> Result<(), BadAlloc> {
        let fixup = CodeFixup {
            offset: self.size(),
            target: symbol,
            addend: 0,
            subtrahend: u32::MAX,
            end: bytes,
            absolute: false,
            branch: true,
            kind: FixupKind::Address,
        };
        vector::push(&mut self.fixups_, fixup)?;
        self.imm(0, u32::from(bytes))
    }
    pub fn relative_symbol_offset(
        &mut self,
        symbol: u32,
        addend: i64,
        bytes: u8,
        branch: bool,
    ) -> Result<(), BadAlloc> {
        let fixup = CodeFixup {
            offset: self.size(),
            target: symbol,
            addend,
            subtrahend: u32::MAX,
            end: bytes,
            absolute: false,
            branch,
            kind: FixupKind::Address,
        };
        vector::push(&mut self.fixups_, fixup)?;
        self.imm(0, u32::from(bytes))
    }
    pub fn jcc_symbol_offset(
        &mut self,
        condition: Cond,
        symbol: u32,
        addend: i64,
    ) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0x0f)?;
        self.byte(0x80 + condition.0)?;
        self.relative_symbol_offset(symbol, addend, 4, false)
    }
    pub fn jmp_symbol_offset(&mut self, symbol: u32, addend: i64) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0xe9)?;
        self.relative_symbol_offset(symbol, addend, 4, false)
    }
    pub fn jcc_symbol(&mut self, condition: Cond, symbol: u32) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0x0f)?;
        self.byte(0x80 + condition.0)?;
        self.relative_symbol(symbol, 4)
    }
    pub fn jmp_symbol(&mut self, symbol: u32) -> Result<(), BadAlloc> {
        self.word_prefix()?;
        self.byte(0xe9)?;
        self.relative_symbol(symbol, 4)
    }
    pub fn call_rm(&mut self, target: &RM) -> Result<(), Error> {
        self.op(0, false, (0xff, 1), 2, target, (false, 0))
    }
    pub fn jmp_rm(&mut self, target: &RM) -> Result<(), Error> {
        self.op(0, false, (0xff, 1), 4, target, (false, 0))
    }
    pub fn label_offset32(&mut self, label: u32, base: u32) -> Result<(), BadAlloc> {
        let r = LabelRef {
            offset: self.size(),
            label,
            size: 4,
            end: 0,
            base,
        };
        crate::compat::cpp_try!(vector::push(&mut self.label_refs_, r));
        self.imm(0, 4)
    }
    pub fn push(&mut self, reg: Reg) -> Result<(), Error> {
        self.op_plus(0, false, 0x50, reg)
    }
    pub fn pop(&mut self, reg: Reg) -> Result<(), Error> {
        self.op_plus(0, false, 0x58, reg)
    }
    pub fn sse(
        &mut self,
        prefix: u8,
        opcode: u8,
        dst: Reg,
        src: &RM,
        rex_w: bool,
    ) -> Result<(), Error> {
        self.op(
            prefix,
            rex_w,
            (0x0f00 | opcode as u32, 2),
            (dst & 15) as u32,
            src,
            (false, 0),
        )
    }
    pub fn sse_store(&mut self, prefix: u8, opcode: u8, dst: &RM, src: Reg) -> Result<(), Error> {
        self.op(
            prefix,
            false,
            (0x0f00 | opcode as u32, 2),
            (src & 15) as u32,
            dst,
            (false, 0),
        )
    }
    pub fn x87(&mut self, opcode: u8, digit: u32, mem: &RM) -> Result<(), Error> {
        self.op(0, false, (opcode as u32, 1), digit, mem, (false, 0))
    }
}
