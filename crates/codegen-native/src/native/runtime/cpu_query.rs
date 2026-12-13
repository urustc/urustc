//! Translation of dev/src/native/runtime/cpu_query.cpp.
use crate::assembler_h::{Assembler, RM};
use crate::compat::vector;
use crate::emitter_cpp::Error;
use crate::emitter_h::{UnwindFacts, unwind_facts::Save};
use crate::image_h::{Image, Section};
use crate::registers_h::*;

pub fn emit_cpu_query(
    image: &mut Image,
    symbol: u32,
    facts: &mut UnwindFacts,
) -> Result<(), Error> {
    while !image.text_.len().is_multiple_of(16) {
        crate::compat::cpp_try!(vector::push(&mut image.text_, 0xcc));
    }
    let start = image.text_.len() as u32;
    crate::compat::cpp_try!(image.define(symbol, Section::Text, start as u64));
    let mut a = Assembler::over(&mut image.text_);
    // C++ move assignment from UnwindFacts() releases the old vector members
    // in declaration order. Whole-value Rust assignment would run Drop in
    // reverse order, so spell out that member assignment at the same boundary.
    facts.push_end = 0;
    facts.frame_end = 0;
    facts.frameless = false;
    facts.reserve = 0;
    facts.reserve_end = 0;
    drop(std::mem::take(&mut facts.saves));
    facts.leave_end = 0;
    facts.ret_end = 0;
    facts.pop_end = [0; 13];
    drop(std::mem::take(&mut facts.returns));
    drop(std::mem::take(&mut facts.prologues));
    drop(std::mem::take(&mut facts.adjusts));
    facts.size = 0;
    drop(std::mem::take(&mut facts.calls));
    drop(std::mem::take(&mut facts.pads));
    crate::compat::cpp_try!(a.push(RBP));
    facts.push_end = a.size().wrapping_sub(start);
    crate::compat::cpp_try!(a.mov_rr(RBP, RSP));
    facts.frame_end = a.size().wrapping_sub(start);
    crate::compat::cpp_try!(a.alu_ri(5, &RM::r(RSP), 16, 8));
    crate::compat::cpp_try!(a.mov_store(&RM::m(RBP, -8, kNoReg, 1), RBX, 8));
    crate::compat::cpp_try!(vector::push(
        &mut facts.saves,
        Save {
            end: a.size().wrapping_sub(start),
            reg: RBX,
            offset: -8,
        },
    ));
    crate::compat::cpp_try!(a.mov_rr(R10, RDX));
    crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), RAX as u32, &RM::r(RDI), (false, 0)));
    crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), RCX as u32, &RM::r(RSI), (false, 0)));
    crate::compat::cpp_try!(a.byte(0x0f));
    crate::compat::cpp_try!(a.byte(0xa2));
    let results = [RAX, RBX, RCX, RDX];
    for reg in 0..4u32 {
        crate::compat::cpp_try!(a.mov_store(
            &RM::m(R10, reg.wrapping_mul(4) as i32, kNoReg, 1),
            results[reg as usize],
            4,
        ));
    }
    crate::compat::cpp_try!(a.mov_load(RBX, &RM::m(RBP, -8, kNoReg, 1), 8, false));
    crate::compat::cpp_try!(a.byte(0xc9));
    facts.leave_end = a.size().wrapping_sub(start);
    crate::compat::cpp_try!(a.ret());
    facts.ret_end = a.size().wrapping_sub(start);
    facts.size = facts.ret_end;
    Ok(())
}

pub fn emit_xstate_query(
    image: &mut Image,
    symbol: u32,
    facts: &mut UnwindFacts,
) -> Result<(), Error> {
    while !image.text_.len().is_multiple_of(16) {
        crate::compat::cpp_try!(vector::push(&mut image.text_, 0xcc));
    }
    let start = image.text_.len() as u32;
    crate::compat::cpp_try!(image.define(symbol, Section::Text, start as u64));
    let mut a = Assembler::over(&mut image.text_);
    // C++ move assignment from UnwindFacts() releases the old vector members
    // in declaration order. Whole-value Rust assignment would run Drop in
    // reverse order, so spell out that member assignment at the same boundary.
    facts.push_end = 0;
    facts.frame_end = 0;
    facts.frameless = false;
    facts.reserve = 0;
    facts.reserve_end = 0;
    drop(std::mem::take(&mut facts.saves));
    facts.leave_end = 0;
    facts.ret_end = 0;
    facts.pop_end = [0; 13];
    drop(std::mem::take(&mut facts.returns));
    drop(std::mem::take(&mut facts.prologues));
    drop(std::mem::take(&mut facts.adjusts));
    facts.size = 0;
    drop(std::mem::take(&mut facts.calls));
    drop(std::mem::take(&mut facts.pads));
    crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), RCX as u32, &RM::r(RDI), (false, 0)));
    crate::compat::cpp_try!(a.byte(0x0f));
    crate::compat::cpp_try!(a.byte(0x01));
    crate::compat::cpp_try!(a.byte(0xd0));
    crate::compat::cpp_try!(a.shift_ri(4, &RM::r(RDX), 32, 8));
    crate::compat::cpp_try!(a.alu_rr(1, RAX, &RM::r(RDX), 8));
    crate::compat::cpp_try!(a.ret());
    facts.ret_end = a.size().wrapping_sub(start);
    facts.size = facts.ret_end;
    Ok(())
}
