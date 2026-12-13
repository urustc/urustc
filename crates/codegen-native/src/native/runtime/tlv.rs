//! Translation of dev/src/native/runtime/tlv.cpp.
use crate::assembler_h::{Assembler, RM};
use crate::compat::vector;
use crate::emitter_cpp::Error;
use crate::emitter_h::{UnwindFacts, unwind_facts::Save};
use crate::image_h::{Image, Section};
use crate::registers_h::*;

pub fn emit_tlv_lookup(
    image: &mut Image,
    symbol: u32,
    facts: &mut UnwindFacts,
) -> Result<(), Error> {
    while !image.text_.len().is_multiple_of(16) {
        crate::compat::cpp_try!(vector::push(&mut image.text_, 0xcc));
    }
    let base = image.text_.len() as u32;
    crate::compat::cpp_try!(image.define(symbol, Section::Text, base as u64));
    let mut a = Assembler::over(&mut image.text_);
    crate::compat::cpp_try!(a.push(RBP));
    facts.push_end = a.size().wrapping_sub(base);
    crate::compat::cpp_try!(a.mov_rr(RBP, RSP));
    facts.frame_end = a.size().wrapping_sub(base);
    crate::compat::cpp_try!(a.byte(0x9c)); // pushfq: a symbol-address move preserves flags
    let saved = [
        RAX, RCX, RDX, RSI, RDI, R8, R9, R10, RBX, R12, R13, R14, R15,
    ];
    for i in 0..saved.len() as u32 {
        crate::compat::cpp_try!(a.push(saved[i as usize]));
        if (kCalleeSavedGprs & reg_bit(saved[i as usize])) != 0 {
            crate::compat::cpp_try!(vector::push(
                &mut facts.saves,
                Save {
                    end: a.size().wrapping_sub(base),
                    reg: saved[i as usize],
                    offset: -16 - 8 * i as i32,
                },
            ));
        }
    }
    // FXSAVE64 preserves SSE, x87 and MXCSR as well as the GP registers.
    // Align dynamically for leaf calls and outgoing arguments being staged.
    crate::compat::cpp_try!(a.alu_ri(5, &RM::r(RSP), 528, 8));
    crate::compat::cpp_try!(a.alu_ri(4, &RM::r(RSP), -16, 8));
    crate::compat::cpp_try!(a.op(
        0,
        true,
        (0x0fae, 2),
        0,
        &RM::m(RSP, 0, kNoReg, 1),
        (false, 0),
    ));
    crate::compat::cpp_try!(a.mov_rr(RDI, R11));
    crate::compat::cpp_try!(a.call_rm(&RM::m(RDI, 0, kNoReg, 1)));
    crate::compat::cpp_try!(a.mov_rr(R11, RAX));
    crate::compat::cpp_try!(a.op(
        0,
        true,
        (0x0fae, 2),
        1,
        &RM::m(RSP, 0, kNoReg, 1),
        (false, 0),
    ));
    crate::compat::cpp_try!(a.lea(RSP, &RM::m(RBP, -112, kNoReg, 1)));
    let mut i = saved.len() as u32;
    while i != 0 {
        crate::compat::cpp_try!(a.pop(saved[(i - 1) as usize]));
        i -= 1;
    }
    crate::compat::cpp_try!(a.byte(0x9d)); // popfq
    crate::compat::cpp_try!(a.byte(0xc9)); // leave
    facts.leave_end = a.size().wrapping_sub(base);
    crate::compat::cpp_try!(a.ret());
    facts.ret_end = a.size().wrapping_sub(base);
    facts.size = a.size().wrapping_sub(base);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlv_lookup_saves_frame_pointer_before_setting_up_frame() {
        let mut image = Image::new();
        // Also exercise prefix padding and function-relative unwind offsets.
        image.text_.push(0x90);
        let symbol = image.add_symbol().unwrap();
        let mut facts = UnwindFacts::default();

        emit_tlv_lookup(&mut image, symbol, &mut facts).unwrap();

        let start = image.symbol(symbol).offset as usize;
        let code = &image.text_const()[start..];
        assert_eq!(start, 16);
        assert_eq!(&code[..4], &[0x55, 0x48, 0x8b, 0xec]);
        assert_eq!(facts.push_end, 1);
        assert_eq!(facts.frame_end, 4);
        assert_eq!(&code[facts.leave_end as usize - 1..], &[0xc9, 0xc3]);
        assert_eq!(facts.ret_end as usize, code.len());
    }
}
