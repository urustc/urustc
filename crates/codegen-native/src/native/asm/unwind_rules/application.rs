use super::{
    allocation_cpp::Error,
    backend_error_h::BackendError,
    dwarf_bytes_h::DwarfBytes,
    native_asm_module_cpp::assembly_diagnostic,
    native_asm_unwind_rules_h::{AssemblyCfiEvent, AssemblyCfiOp, AssemblyCfiRules, State},
    target_model_h::Architecture,
};
use crate::compat::{BadAlloc, vector};

fn bad(event: &AssemblyCfiEvent, message: &[u8]) -> Error {
    assembly_diagnostic(b"assembly CFI line ", event.line, message)
}

fn difference(event: &AssemblyCfiEvent, a: i64, b: i64) -> Result<i64, Error> {
    if (b > 0 && a < i64::MIN + b) || (b < 0 && a > i64::MAX + b) {
        return Err(bad(event, b"CFI offset arithmetic exceeds 64 bits"));
    }
    Ok(a - b)
}

fn factor(event: &AssemblyCfiEvent, offset: i64, word_bytes: i64) -> Result<i64, Error> {
    if offset % word_bytes != 0 {
        return Err(bad(
            event,
            b"CFI saved offset must be a multiple of the machine word",
        ));
    }
    Ok(offset / -word_bytes)
}

impl AssemblyCfiRules {
    pub(super) fn new(simple: bool, architecture: Architecture) -> Result<Self, BadAlloc> {
        // A call pushes its return address on x86. On AArch64 the frame is
        // at `sp`, which the CIE states as the first rule.
        let (word_bytes, offset, reg) = match architecture {
            Architecture::I386 => (4, 4, 4),
            Architecture::AArch64 => (8, 0, 31),
            _ => (8, 8, 7),
        };
        let mut bytes = Vec::new();
        if architecture == Architecture::AArch64 && !simple {
            vector::insert_copy(&mut bytes, &[0x0c, 31, 0])?;
        }
        Ok(Self {
            state_: State {
                offset,
                reg,
                offset_known: !simple,
            },
            word_bytes_: word_bytes,
            stack_: Vec::new(),
            bytes_: bytes,
            pc_: 0,
        })
    }

    fn advance(&mut self, pc: u32) -> Result<(), Error> {
        if pc < self.pc_ {
            return Err(BackendError::from_cstr(
                c"assembly CFI line 1: CFI locations are not ordered",
            )?
            .into());
        }
        let delta = pc - self.pc_;
        let mut out = DwarfBytes::new(&mut self.bytes_);
        if delta < 64 {
            if delta != 0 {
                out.fixed(u64::from(0x40 + delta), 1)?;
            }
        } else if delta <= 255 {
            out.fixed(0x02, 1)?;
            out.fixed(delta.into(), 1)?;
        } else if delta <= 65535 {
            out.fixed(0x03, 1)?;
            out.fixed(delta.into(), 2)?;
        } else {
            out.fixed(0x04, 1)?;
            out.fixed(delta.into(), 4)?;
        }
        self.pc_ = pc;
        Ok(())
    }

    fn cfa(&mut self, event: &AssemblyCfiEvent) -> Result<(), Error> {
        let mut out = DwarfBytes::new(&mut self.bytes_);
        {
            if event.op == AssemblyCfiOp::DefRegister {
                self.state_.reg = event.reg;
                out.fixed(0x0d, 1)?;
                out.uleb(event.reg.into())?;
                return Ok(());
            }
            if event.op == AssemblyCfiOp::Adjust {
                if !self.state_.offset_known {
                    return Err(bad(
                        event,
                        b"relative CFI adjustment has no known CFA offset",
                    ));
                }
                if event.value == i64::MIN {
                    if self.state_.offset < 0 {
                        return Err(bad(event, b"CFI offset arithmetic exceeds 64 bits"));
                    }
                    self.state_.offset = self.state_.offset.wrapping_add(event.value);
                } else {
                    self.state_.offset = difference(event, self.state_.offset, -event.value)?;
                }
            } else {
                self.state_.offset = event.value;
                self.state_.offset_known = true;
            }
            let complete = event.op == AssemblyCfiOp::DefCfa;
            if complete {
                self.state_.reg = event.reg;
            }
            if self.state_.offset >= 0 {
                out.fixed(if complete { 0x0c } else { 0x0e }, 1)?;
                if complete {
                    out.uleb(self.state_.reg.into())?;
                }
                out.uleb(self.state_.offset as u64)?;
            } else {
                out.fixed(if complete { 0x12 } else { 0x13 }, 1)?;
                if complete {
                    out.uleb(self.state_.reg.into())?;
                }
                out.sleb(factor(event, self.state_.offset, self.word_bytes_)?)?;
            }
        }
        Ok(())
    }

    fn saved(&mut self, event: &AssemblyCfiEvent) -> Result<(), Error> {
        let mut offset = event.value;
        if event.op == AssemblyCfiOp::RelOffset {
            if !self.state_.offset_known {
                return Err(bad(
                    event,
                    b"relative saved register has no known CFA offset",
                ));
            }
            offset = difference(event, offset, self.state_.offset)?;
        }
        let units = factor(event, offset, self.word_bytes_)?;
        let mut out = DwarfBytes::new(&mut self.bytes_);
        let value = event.op == AssemblyCfiOp::ValOffset;
        if units >= 0 {
            if !value && event.reg < 64 {
                out.fixed(u64::from(0x80 + event.reg), 1)?;
            } else {
                out.fixed(if value { 0x14 } else { 0x05 }, 1)?;
                out.uleb(event.reg.into())?;
            }
            out.uleb(units as u64)?;
        } else {
            out.fixed(if value { 0x15 } else { 0x11 }, 1)?;
            out.uleb(event.reg.into())?;
            out.sleb(units)?;
        }
        Ok(())
    }

    pub(super) fn apply(&mut self, event: &AssemblyCfiEvent, pc: u32) -> Result<(), Error> {
        use AssemblyCfiOp::*;
        self.advance(pc)?;
        let mut out = DwarfBytes::new(&mut self.bytes_);
        match event.op {
            DefCfa | DefRegister | DefOffset | Adjust => self.cfa(event)?,
            Offset | RelOffset | ValOffset => self.saved(event)?,
            Register => {
                out.fixed(0x09, 1)?;
                out.uleb(event.reg.into())?;
                out.uleb(event.second.into())?;
            }
            Restore => {
                if event.reg < 64 {
                    out.fixed(u64::from(0xc0 + event.reg), 1)?;
                } else {
                    out.fixed(0x06, 1)?;
                    out.uleb(event.reg.into())?;
                }
            }
            Undefined | Same => {
                out.fixed(if event.op == Undefined { 0x07 } else { 0x08 }, 1)?;
                out.uleb(event.reg.into())?;
            }
            Remember => {
                if self.stack_.len() >= 64 {
                    return Err(bad(event, b"CFI state stack exceeds limit"));
                }
                vector::push(&mut self.stack_, self.state_)?;
                out.fixed(0x0a, 1)?;
            }
            RestoreState => {
                let Some(state) = self.stack_.last() else {
                    return Err(bad(event, b"CFI restore has no remembered state"));
                };
                self.state_ = *state;
                self.stack_.pop();
                out.fixed(0x0b, 1)?;
            }
            Escape => vector::insert_copy(&mut self.bytes_, &event.bytes)?,
            _ => {
                return Err(bad(
                    event,
                    b"CFI metadata cannot appear in the frame rule stream",
                ));
            }
        }
        Ok(())
    }
}
