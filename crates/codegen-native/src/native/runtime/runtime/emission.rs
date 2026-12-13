//! Translation of dev/src/native/runtime/runtime.cpp.
use crate::assembler_h::{Assembler, OwnerAssembler, RM};
use crate::compat::{BadAlloc, vector};
use crate::cpu_query_cpp::{emit_cpu_query, emit_xstate_query};
use crate::eh_record_h::*;
use crate::emitter_cpp::Error;
use crate::emitter_h::{RuntimeSymbols, UnwindFacts};
use crate::image_h::{Image, Section};
use crate::ir_symbol_model_h::{SR_CPU_QUERY, SR_XSTATE_QUERY};
use crate::lowir_instruction_h::kNoId;
use crate::lowir_program_h::{Program, SymbolKind};
use crate::mir_h::Startup;
use crate::registers_h::*;
use crate::target_h::Target;
use std::ffi::CStr;

pub const kEhTopSymbol: &CStr = c"__cppgm_eh_top";
pub const kEhPayloadSymbol: &CStr = c"__cppgm_eh_payload";
pub const kEhSelectorSymbol: &CStr = c"__cppgm_eh_selector";
pub const kEhDispatchSymbol: &CStr = c"__cppgm_eh_dispatch";
pub const kEhUncaughtSymbol: &CStr = c"__cppgm_eh_uncaught";
pub const kEhCatchSymbol: &CStr = c"__cppgm_eh_catch";
pub const kWideDivisionSymbols: [&CStr; 4] = [c"__divti3", c"__udivti3", c"__modti3", c"__umodti3"];
pub const kFloatConversionSymbols: [&CStr; 12] = [
    c"__floattisf",
    c"__floattidf",
    c"__floattixf",
    c"__floatuntisf",
    c"__floatuntidf",
    c"__floatuntixf",
    c"__fixsfti",
    c"__fixdfti",
    c"__fixxfti",
    c"__fixunssfti",
    c"__fixunsdfti",
    c"__fixunsxfti",
];

fn align_text(image: &mut Image) -> Result<(), BadAlloc> {
    let text = &mut image.text_;
    while !text.len().is_multiple_of(16) {
        crate::compat::cpp_try!(vector::push(text, 0xcc));
    }
    Ok(())
}

fn begin_routine(image: &mut Image) -> Result<u32, BadAlloc> {
    crate::compat::cpp_try!(align_text(image));
    let symbol: u32 = crate::compat::cpp_try!(image.add_symbol());
    crate::compat::cpp_try!(image.define(symbol, Section::Text, image.text_.len() as u64));
    Ok(symbol)
}

// The builtin runtime's string routines: strlen scans 16 bytes at a time,
// memcmp and short fills are byte loops, the copies use the string
// instructions.
fn emit_builtin(a: &mut Assembler, name: &CStr) -> Result<(), Error> {
    if name == c"cppgm_builtin_strlen" {
        // An aligned 16-byte load never crosses a page, so the scan reads
        // the aligned chunks holding the string; the first chunk's bytes
        // before the string's start are shifted out of its NUL mask. The
        // O1 call-site probe (x86/emitter.cpp strlen_prefix) calls this
        // for strings of 16 bytes or more, which a byte loop_label would walk at
        // a byte per iteration.
        let chunk: Reg = XMM0 + 1;
        let loop_label: u32 = crate::compat::cpp_try!(a.new_label());
        let first: u32 = crate::compat::cpp_try!(a.new_label());
        crate::compat::cpp_try!(a.mov_rr(RAX, RDI));
        crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), RCX as u32, &RM::r(RDI), (false, 0),)); // mov ecx, edi
        crate::compat::cpp_try!(a.alu_ri(4, &RM::r(RAX), -16, 8)); // and rax, -16
        crate::compat::cpp_try!(a.alu_ri(4, &RM::r(RCX), 15, 4)); // and ecx, 15
        crate::compat::cpp_try!(a.sse(0x66, 0xef, XMM0, &RM::r(XMM0), false)); // pxor xmm0, xmm0
        crate::compat::cpp_try!(a.sse(0x66, 0x6f, chunk, &RM::m(RAX, 0, kNoReg, 1), false,)); // movdqa xmm1, [rax]
        crate::compat::cpp_try!(a.sse(0x66, 0x74, chunk, &RM::r(XMM0), false)); // pcmpeqb xmm1, xmm0
        crate::compat::cpp_try!(a.op(
            0x66,
            false,
            (0x0fd7, 2),
            RDX as u32,
            &RM::r(chunk),
            (false, 0),
        )); // pmovmskb edx, xmm1
        crate::compat::cpp_try!(a.shift_cl(5, &RM::r(RDX), 4)); // shr edx, cl
        crate::compat::cpp_try!(a.op(0, false, (0x85, 1), RDX as u32, &RM::r(RDX), (false, 0),)); // test edx, edx
        crate::compat::cpp_try!(a.jcc_short(CC_NE, first));
        a.bind(loop_label);
        crate::compat::cpp_try!(a.alu_ri(0, &RM::r(RAX), 16, 8));
        crate::compat::cpp_try!(a.sse(0x66, 0x6f, chunk, &RM::m(RAX, 0, kNoReg, 1), false,));
        crate::compat::cpp_try!(a.sse(0x66, 0x74, chunk, &RM::r(XMM0), false));
        crate::compat::cpp_try!(a.op(
            0x66,
            false,
            (0x0fd7, 2),
            RDX as u32,
            &RM::r(chunk),
            (false, 0),
        ));
        crate::compat::cpp_try!(a.op(0, false, (0x85, 1), RDX as u32, &RM::r(RDX), (false, 0),));
        crate::compat::cpp_try!(a.jcc_short(CC_E, loop_label));
        crate::compat::cpp_try!(a.op(0, false, (0x0fbc, 2), RDX as u32, &RM::r(RDX), (false, 0),)); // bsf edx, edx
        crate::compat::cpp_try!(a.alu_rr(0, RAX, &RM::r(RDX), 8));
        crate::compat::cpp_try!(a.alu_rr(5, RAX, &RM::r(RDI), 8));
        crate::compat::cpp_try!(a.ret());
        a.bind(first);
        crate::compat::cpp_try!(a.op(0, false, (0x0fbc, 2), RAX as u32, &RM::r(RDX), (false, 0),)); // bsf eax, edx
        crate::compat::cpp_try!(a.ret());
    } else if name == c"cppgm_builtin_memcpy" {
        crate::compat::cpp_try!(a.mov_rr(RAX, RDI));
        crate::compat::cpp_try!(a.mov_rr(RCX, RDX));
        crate::compat::cpp_try!(a.byte(0xf3));
        crate::compat::cpp_try!(a.byte(0xa4));
        crate::compat::cpp_try!(a.ret());
    } else if name == c"cppgm_builtin_memmove" {
        let forward: u32 = crate::compat::cpp_try!(a.new_label());
        crate::compat::cpp_try!(a.mov_rr(RAX, RDI));
        crate::compat::cpp_try!(a.mov_rr(RCX, RDX));
        crate::compat::cpp_try!(a.alu_rr(7, RDI, &RM::r(RSI), 8));
        crate::compat::cpp_try!(a.jcc_short(CC_BE, forward));
        crate::compat::cpp_try!(a.lea(R11, &RM::m(RSI, 0, RDX, 1)));
        crate::compat::cpp_try!(a.alu_rr(7, RDI, &RM::r(R11), 8));
        crate::compat::cpp_try!(a.jcc_short(CC_AE, forward));
        crate::compat::cpp_try!(a.lea(RSI, &RM::m(RSI, -1, RDX, 1)));
        crate::compat::cpp_try!(a.lea(RDI, &RM::m(RDI, -1, RDX, 1)));
        crate::compat::cpp_try!(a.byte(0xfd)); // std
        crate::compat::cpp_try!(a.byte(0xf3));
        crate::compat::cpp_try!(a.byte(0xa4));
        crate::compat::cpp_try!(a.byte(0xfc)); // cld
        crate::compat::cpp_try!(a.ret());
        a.bind(forward);
        crate::compat::cpp_try!(a.byte(0xf3));
        crate::compat::cpp_try!(a.byte(0xa4));
        crate::compat::cpp_try!(a.ret());
    } else if name == c"cppgm_builtin_memset" {
        // Below 32 bytes a byte loop_label: rep stosb's start-up costs more
        // than the stores (an 8-byte fill 2.3x slower than the loop_label it
        // replaces in a lowiropt fill call).
        let large: u32 = crate::compat::cpp_try!(a.new_label());
        let loop_label: u32 = crate::compat::cpp_try!(a.new_label());
        let done: u32 = crate::compat::cpp_try!(a.new_label());
        crate::compat::cpp_try!(a.mov_rr(R11, RDI));
        crate::compat::cpp_try!(a.op(0, false, (0x8b, 1), RAX as u32, &RM::r(RSI), (false, 0),)); // mov eax, esi
        crate::compat::cpp_try!(a.alu_ri(7, &RM::r(RDX), 32, 8));
        crate::compat::cpp_try!(a.jcc_short(CC_AE, large));
        crate::compat::cpp_try!(a.op(0, true, (0x85, 1), RDX as u32, &RM::r(RDX), (false, 0))); // test rdx, rdx
        crate::compat::cpp_try!(a.jcc_short(CC_E, done));
        a.bind(loop_label);
        crate::compat::cpp_try!(a.mov_store(&RM::m(RDI, 0, kNoReg, 1), RAX, 1));
        crate::compat::cpp_try!(a.alu_ri(0, &RM::r(RDI), 1, 8));
        crate::compat::cpp_try!(a.alu_ri(5, &RM::r(RDX), 1, 8));
        crate::compat::cpp_try!(a.jcc_short(CC_NE, loop_label));
        a.bind(done);
        crate::compat::cpp_try!(a.mov_rr(RAX, R11));
        crate::compat::cpp_try!(a.ret());
        a.bind(large);
        crate::compat::cpp_try!(a.mov_rr(RCX, RDX));
        crate::compat::cpp_try!(a.byte(0xf3));
        crate::compat::cpp_try!(a.byte(0xaa));
        crate::compat::cpp_try!(a.mov_rr(RAX, R11));
        crate::compat::cpp_try!(a.ret());
    } else if name == c"cppgm_builtin_memcmp" {
        let loop_label: u32 = crate::compat::cpp_try!(a.new_label());
        let differ: u32 = crate::compat::cpp_try!(a.new_label());
        let equal: u32 = crate::compat::cpp_try!(a.new_label());
        a.bind(loop_label);
        crate::compat::cpp_try!(a.op(0, true, (0x85, 1), RDX as u32, &RM::r(RDX), (false, 0))); // test rdx, rdx
        crate::compat::cpp_try!(a.jcc_short(CC_E, equal));
        crate::compat::cpp_try!(a.mov_load(RAX, &RM::m(RDI, 0, kNoReg, 1), 1, false));
        crate::compat::cpp_try!(a.mov_load(RCX, &RM::m(RSI, 0, kNoReg, 1), 1, false));
        crate::compat::cpp_try!(a.alu_rr(7, RAX, &RM::r(RCX), 4));
        crate::compat::cpp_try!(a.jcc_short(CC_NE, differ));
        crate::compat::cpp_try!(a.alu_ri(0, &RM::r(RDI), 1, 8));
        crate::compat::cpp_try!(a.alu_ri(0, &RM::r(RSI), 1, 8));
        crate::compat::cpp_try!(a.alu_ri(5, &RM::r(RDX), 1, 8));
        crate::compat::cpp_try!(a.jmp_short(loop_label));
        a.bind(differ);
        crate::compat::cpp_try!(a.alu_rr(5, RAX, &RM::r(RCX), 4));
        crate::compat::cpp_try!(a.ret());
        a.bind(equal);
        crate::compat::cpp_try!(a.op(0, false, (0x33, 1), RAX as u32, &RM::r(RAX), (false, 0),));
        crate::compat::cpp_try!(a.ret());
    }
    Ok(())
}

// The external C `atexit` (Startup::atexit) defined at `symbol`: pushes
// the callback in rdi onto the list at `state` (head, then the bump
// pointer and end of the page its 16-byte nodes, callback and next, are
// carved from; a new page is mapped when it is used up). Returns 0, or
// -1 when no page can be mapped.
fn emit_exit_registration(image: &mut Image, symbol: u32, state: u32) -> Result<(), Error> {
    let mut a = OwnerAssembler::new(image);
    crate::compat::cpp_try!(align_text(a.owner()));
    {
        let image = a.owner();
        let at = image.text_.len() as u64;
        crate::compat::cpp_try!(image.define(symbol, Section::Text, at));
    }
    let carve: u32 = crate::compat::cpp_try!(a.new_label());
    let failed: u32 = crate::compat::cpp_try!(a.new_label());
    crate::compat::cpp_try!(a.mov_load(RAX, &RM::rip(state, 8), 8, false));
    crate::compat::cpp_try!(a.alu_rr(7, RAX, &RM::rip(state, 16), 8)); // cmp rax, end (both 0 at first)
    crate::compat::cpp_try!(a.jcc_short(CC_NE, carve));
    crate::compat::cpp_try!(a.push(RDI));
    let target = a.owner().target;
    crate::compat::cpp_try!(a.mov_ri(
        RAX,
        if target == Target::MacOS {
            0x20000c5
        } else {
            9
        },
    )); // mmap(0, 4096, read|write, private|anonymous, -1, 0)
    crate::compat::cpp_try!(a.mov_ri(RDI, 0));
    crate::compat::cpp_try!(a.mov_ri(RSI, 4096));
    crate::compat::cpp_try!(a.mov_ri(RDX, 3));
    let target = a.owner().target;
    crate::compat::cpp_try!(a.mov_ri(
        R10,
        if target == Target::MacOS {
            0x1002
        } else {
            0x22
        },
    ));
    crate::compat::cpp_try!(a.mov_ri(R8, -1));
    crate::compat::cpp_try!(a.mov_ri(R9, 0));
    crate::compat::cpp_try!(a.byte(0x0f));
    crate::compat::cpp_try!(a.byte(0x05));
    crate::compat::cpp_try!(a.pop(RDI));
    if a.owner().target == Target::MacOS {
        crate::compat::cpp_try!(a.jcc_short(CC_B, failed));
    }
    crate::compat::cpp_try!(a.op(0, true, (0x85, 1), RAX as u32, &RM::r(RAX), (false, 0))); // test rax, rax: -errno on failure
    crate::compat::cpp_try!(a.jcc_short(CC_S, failed));
    crate::compat::cpp_try!(a.lea(RDX, &RM::m(RAX, 4096, kNoReg, 1)));
    crate::compat::cpp_try!(a.mov_store(&RM::rip(state, 16), RDX, 8));
    a.bind(carve);
    crate::compat::cpp_try!(a.lea(RDX, &RM::m(RAX, 16, kNoReg, 1)));
    crate::compat::cpp_try!(a.mov_store(&RM::rip(state, 8), RDX, 8));
    crate::compat::cpp_try!(a.mov_store(&RM::m(RAX, 0, kNoReg, 1), RDI, 8));
    crate::compat::cpp_try!(a.mov_load(RDX, &RM::rip(state, 0), 8, false));
    crate::compat::cpp_try!(a.mov_store(&RM::m(RAX, 8, kNoReg, 1), RDX, 8));
    crate::compat::cpp_try!(a.mov_store(&RM::rip(state, 0), RAX, 8));
    crate::compat::cpp_try!(a.mov_ri(RAX, 0));
    crate::compat::cpp_try!(a.ret());
    a.bind(failed);
    crate::compat::cpp_try!(a.mov_ri(RAX, -1));
    crate::compat::cpp_try!(a.ret());
    a.resolve_labels();
    {
        let (image, fixups) = a.owner_fixups();
        crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    }
    Ok(())
}

// Runs the registered callbacks, most recent first (C++11 18.5p8), each
// unlinked before its call so one it registers runs next.
fn emit_exit_drain(a: &mut Assembler, state: u32) -> Result<(), Error> {
    let loop_label: u32 = crate::compat::cpp_try!(a.new_label());
    let done: u32 = crate::compat::cpp_try!(a.new_label());
    a.bind(loop_label);
    crate::compat::cpp_try!(a.mov_load(RDI, &RM::rip(state, 0), 8, false));
    crate::compat::cpp_try!(a.op(0, true, (0x85, 1), RDI as u32, &RM::r(RDI), (false, 0))); // test rdi, rdi
    crate::compat::cpp_try!(a.jcc_short(CC_E, done));
    crate::compat::cpp_try!(a.mov_load(RAX, &RM::m(RDI, 8, kNoReg, 1), 8, false));
    crate::compat::cpp_try!(a.mov_store(&RM::rip(state, 0), RAX, 8));
    crate::compat::cpp_try!(a.call_rm(&RM::m(RDI, 0, kNoReg, 1)));
    crate::compat::cpp_try!(a.jmp_short(loop_label));
    a.bind(done);
    Ok(())
}

pub fn emit_exit(a: &mut Assembler, status: Reg, target: Target) -> Result<(), Error> {
    if status != RDI {
        crate::compat::cpp_try!(a.mov_rr(RDI, status));
    }
    crate::compat::cpp_try!(a.mov_ri(
        RAX,
        if target == Target::MacOS {
            0x2000001
        } else {
            231
        },
    ));
    crate::compat::cpp_try!(a.byte(0x0f));
    crate::compat::cpp_try!(a.byte(0x05));
    Ok(())
}

pub fn builtin_known(name: &CStr) -> bool {
    name == c"cppgm_builtin_strlen"
        || name == c"cppgm_builtin_memcpy"
        || name == c"cppgm_builtin_memmove"
        || name == c"cppgm_builtin_memset"
        || name == c"cppgm_builtin_memcmp"
}

pub fn emit_builtin_routine(image: &mut Image, symbol: u32, name: &CStr) -> Result<(), Error> {
    let mut a = OwnerAssembler::new(image);
    crate::compat::cpp_try!(align_text(a.owner()));
    {
        let image = a.owner();
        let at = image.text_.len() as u64;
        crate::compat::cpp_try!(image.define(symbol, Section::Text, at));
    }
    crate::compat::cpp_try!(emit_builtin(&mut a, name));
    a.resolve_labels();
    Ok(())
}

pub fn emit_tls_wrapper(
    image: &mut Image,
    symbol: u32,
    object: u32,
    mut facts: Option<&mut UnwindFacts>,
) -> Result<(), Error> {
    let mut a = OwnerAssembler::new(image);
    crate::compat::cpp_try!(align_text(a.owner()));
    {
        let image = a.owner();
        let at = image.text_.len() as u64;
        crate::compat::cpp_try!(image.define(symbol, Section::Text, at));
    }
    let base = a.owner().text_.len() as u32;
    if let Some(facts) = facts.as_deref_mut() {
        crate::compat::cpp_try!(a.push(RBP));
        facts.push_end = a.size().wrapping_sub(base);
        crate::compat::cpp_try!(a.mov_rr(RBP, RSP));
        facts.frame_end = a.size().wrapping_sub(base);
        crate::compat::cpp_try!(a.mov_tlv(RDI, object));
        crate::compat::cpp_try!(a.call_rm(&RM::m(RDI, 0, kNoReg, 1)));
        crate::compat::cpp_try!(a.byte(0xc9));
        facts.leave_end = a.size().wrapping_sub(base);
    } else {
        crate::compat::cpp_try!(a.lea(RAX, &RM::rip(object, 0)));
    }
    crate::compat::cpp_try!(a.ret());
    if let Some(facts) = facts {
        facts.ret_end = a.size().wrapping_sub(base);
        facts.size = facts.ret_end;
    }
    {
        let (image, fixups) = a.owner_fixups();
        crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    }
    Ok(())
}

pub fn emit_jump_thunk(
    image: &mut Image,
    symbol: u32,
    target: u32,
    self_reg: Reg,
    adjustment: i64,
    vcall_offset: i64,
) -> Result<(), Error> {
    let mut a = OwnerAssembler::new(image);
    crate::compat::cpp_try!(align_text(a.owner()));
    {
        let image = a.owner();
        let at = image.text_.len() as u64;
        crate::compat::cpp_try!(image.define(symbol, Section::Text, at));
    }
    if adjustment != 0 {
        crate::compat::cpp_try!(a.alu_ri(0, &RM::r(self_reg), adjustment, 8)); // add self, adjustment
    }
    if vcall_offset != 0 {
        crate::compat::cpp_try!(a.mov_load(R10, &RM::m(self_reg, 0, kNoReg, 1), 8, false));
        crate::compat::cpp_try!(a.alu_rr(
            0,
            self_reg,
            &RM::m(R10, vcall_offset as i32, kNoReg, 1),
            8,
        )); // add self, [r10 + vcall]
    }
    crate::compat::cpp_try!(a.jmp_symbol(target));
    {
        let (image, fixups) = a.owner_fixups();
        crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    }
    Ok(())
}

pub fn declare_runtime(image: &mut Image, runtime: &mut RuntimeSymbols) -> Result<(), BadAlloc> {
    runtime.eh_top = crate::compat::cpp_try!(image.add_symbol());
    let offset = crate::compat::cpp_try!(image.reserve(Section::Bss, 8, 8));
    crate::compat::cpp_try!(image.define(runtime.eh_top, Section::Bss, offset));
    runtime.eh_payload = crate::compat::cpp_try!(image.add_symbol());
    let offset = crate::compat::cpp_try!(image.reserve(Section::Bss, 16, 16));
    crate::compat::cpp_try!(image.define(runtime.eh_payload, Section::Bss, offset));
    runtime.eh_selector = crate::compat::cpp_try!(image.add_symbol());
    let offset = crate::compat::cpp_try!(image.reserve(Section::Bss, 8, 8));
    crate::compat::cpp_try!(image.define(runtime.eh_selector, Section::Bss, offset));
    runtime.eh_dispatch = crate::compat::cpp_try!(image.add_symbol());
    runtime.eh_uncaught = crate::compat::cpp_try!(image.add_symbol());
    runtime.eh_catch = crate::compat::cpp_try!(image.add_symbol());
    for k in 0..4u32 {
        runtime.wide_division[k as usize] = crate::compat::cpp_try!(image.add_symbol());
    }
    for k in 0..12u32 {
        runtime.float_conversion[k as usize] = crate::compat::cpp_try!(image.add_symbol());
    }
    Ok(())
}

pub fn emit_dispatcher(image: &mut Image, runtime: &RuntimeSymbols) -> Result<(), Error> {
    let mut a = OwnerAssembler::new(image);
    // An exception with no handler left terminates the process.
    crate::compat::cpp_try!(align_text(a.owner()));
    {
        let image = a.owner();
        let at = image.text_.len() as u64;
        crate::compat::cpp_try!(image.define(runtime.eh_uncaught, Section::Text, at));
    }
    crate::compat::cpp_try!(a.mov_ri(RDI, 134));
    let target = a.owner().target;
    crate::compat::cpp_try!(emit_exit(&mut a, RDI, target));
    // Throw/resume: drop the active records on top (their landings are
    // abandoned), mark the innermost remaining record active, restore the
    // frame and callee-saved registers it captured, and continue at its
    // landing; the record stays on the stack while the landing runs (a
    // record below the frame saved itself as RSP: eh_record.h).
    crate::compat::cpp_try!(align_text(a.owner()));
    {
        let image = a.owner();
        let at = image.text_.len() as u64;
        crate::compat::cpp_try!(image.define(runtime.eh_dispatch, Section::Text, at));
    }
    let next: u32 = crate::compat::cpp_try!(a.new_label());
    let skip: u32 = crate::compat::cpp_try!(a.new_label());
    let found: u32 = crate::compat::cpp_try!(a.new_label());
    crate::compat::cpp_try!(a.mov_load(R11, &RM::rip(runtime.eh_top, 0), 8, false));
    a.bind(next);
    crate::compat::cpp_try!(a.op(0, true, (0x85, 1), R11 as u32, &RM::r(R11), (false, 0))); // test r11, r11
    crate::compat::cpp_try!(a.jcc_short(CC_NE, skip));
    crate::compat::cpp_try!(a.jmp_symbol(runtime.eh_uncaught));
    a.bind(skip);
    crate::compat::cpp_try!(a.op(
        0,
        false,
        (0xf6, 1),
        0,
        &RM::m(R11, kEhRbp, kNoReg, 1),
        (true, 1),
    )); // test byte [r11+saved rbp], active
    crate::compat::cpp_try!(a.imm(kEhActive as i64, 1));
    crate::compat::cpp_try!(a.jcc_short(CC_E, found));
    crate::compat::cpp_try!(a.mov_load(R11, &RM::m(R11, kEhPrev, kNoReg, 1), 8, false));
    crate::compat::cpp_try!(a.jmp_short(next));
    a.bind(found);
    crate::compat::cpp_try!(a.alu_ri(1, &RM::m(R11, kEhRbp, kNoReg, 1), kEhActive as i64, 1,)); // or byte [r11+saved rbp], active
    crate::compat::cpp_try!(a.mov_store(&RM::rip(runtime.eh_top, 0), R11, 8));
    let saved: [Reg; 5] = [RBX, R12, R13, R14, R15];
    for k in 0..5u32 {
        crate::compat::cpp_try!(a.mov_load(
            saved[k as usize],
            &RM::m(R11, kEhSaved + 8 * k as i32, kNoReg, 1),
            8,
            false,
        ));
    }
    crate::compat::cpp_try!(a.mov_load(RBP, &RM::m(R11, kEhRbp, kNoReg, 1), 8, false));
    crate::compat::cpp_try!(a.alu_ri(4, &RM::r(RBP), (!(kEhStateBits as i32)) as i64, 8)); // and rbp, ~state
    crate::compat::cpp_try!(a.mov_load(RSP, &RM::m(R11, kEhRsp, kNoReg, 1), 8, false));
    crate::compat::cpp_try!(a.mov_store_imm(&RM::rip(runtime.eh_selector, 0), 0, 8));
    crate::compat::cpp_try!(a.op(
        0,
        false,
        (0xff, 1),
        4,
        &RM::m(R11, kEhTarget, kNoReg, 1),
        (false, 0),
    )); // jmp [r11+target]
    a.resolve_labels();
    {
        let (image, fixups) = a.owner_fixups();
        crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    }
    Ok(())
}

pub fn emit_runtime(
    image: &mut Image,
    program: &Program,
    startup: &Startup,
    runtime: &RuntimeSymbols,
) -> Result<u32, Error> {
    crate::compat::cpp_try!(emit_dispatcher(image, runtime));
    let mut a = OwnerAssembler::new(image);
    // Declared functions the runtime provides.
    let mut s: u32 = 0;
    while (s as usize) < program.symbols.len() {
        let symbol = &program.symbols[s as usize];
        if symbol.kind != SymbolKind::FunctionDeclaration
            || a.owner().symbol(s).section != Section::Undefined
            || !crate::lowir_assembly_functions_cpp::find_assembly_function(program, s).is_null()
        {
            s = s.wrapping_add(1);
            continue;
        }
        if symbol.metadata.facts.role == SR_CPU_QUERY
            || symbol.metadata.facts.role == SR_XSTATE_QUERY
        {
            let mut facts = UnwindFacts::default();
            if symbol.metadata.facts.role == SR_CPU_QUERY {
                crate::compat::cpp_try!(emit_cpu_query(a.owner(), s, &mut facts));
            } else {
                crate::compat::cpp_try!(emit_xstate_query(a.owner(), s, &mut facts));
            }
            s = s.wrapping_add(1);
            continue;
        }
        if symbol.metadata.tls_for != kNoId {
            crate::compat::cpp_try!(emit_tls_wrapper(
                a.owner(),
                s,
                symbol.metadata.tls_for,
                None,
            ));
            s = s.wrapping_add(1);
            continue;
        }
        let object = if symbol.metadata.object != 0 {
            Some(program.spelling_cstr(symbol.metadata.object))
        } else {
            None
        };
        if let Some(object) = object
            && builtin_known(object)
        {
            crate::compat::cpp_try!(emit_builtin_routine(a.owner(), s, object));
        }
        s = s.wrapping_add(1);
    }
    let mut exit_state = kNoId;
    if startup.atexit != kNoId {
        exit_state = crate::compat::cpp_try!(a.owner().add_symbol());
        let offset = crate::compat::cpp_try!(a.owner().reserve(Section::Bss, 24, 8));
        crate::compat::cpp_try!(a.owner().define(exit_state, Section::Bss, offset));
        crate::compat::cpp_try!(emit_exit_registration(
            a.owner(),
            startup.atexit,
            exit_state,
        ));
    }
    // Process entry.
    let start: u32 = crate::compat::cpp_try!(begin_routine(a.owner()));
    let arguments = if a.owner().target == Target::MacOS {
        R12
    } else {
        RSP
    };
    if a.owner().target == Target::MacOS {
        crate::compat::cpp_try!(a.mov_rr(arguments, RSP));
        crate::compat::cpp_try!(a.alu_ri(4, &RM::r(RSP), -16, 8));
    }
    for function in &startup.constructors {
        crate::compat::cpp_try!(a.call_symbol(*function));
    }
    if startup.init != kNoId {
        crate::compat::cpp_try!(a.call_symbol(startup.init));
    }
    if startup.entry_params >= 1 {
        crate::compat::cpp_try!(a.mov_load(RDI, &RM::m(arguments, 0, kNoReg, 1), 8, false));
        crate::compat::cpp_try!(a.lea(RSI, &RM::m(arguments, 8, kNoReg, 1)));
    }
    crate::compat::cpp_try!(a.call_symbol(startup.entry));
    if startup.fini != kNoId || startup.atexit != kNoId || !startup.destructors.is_empty() {
        crate::compat::cpp_try!(a.mov_rr(R12, RAX));
        if startup.atexit != kNoId {
            crate::compat::cpp_try!(emit_exit_drain(&mut a, exit_state));
        }
        if startup.fini != kNoId {
            crate::compat::cpp_try!(a.call_symbol(startup.fini));
        }
        for &function in &startup.destructors {
            crate::compat::cpp_try!(a.call_symbol(function));
        }
        let target = a.owner().target;
        crate::compat::cpp_try!(emit_exit(&mut a, R12, target));
    } else {
        let target = a.owner().target;
        crate::compat::cpp_try!(emit_exit(&mut a, RAX, target));
    }
    a.resolve_labels();
    {
        let (image, fixups) = a.owner_fixups();
        crate::compat::cpp_try!(image.add_code_fixups(fixups, 0));
    }
    Ok(start)
}
