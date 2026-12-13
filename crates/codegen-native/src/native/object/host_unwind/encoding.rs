//! Translation of dev/src/native/object/host_unwind.cpp.
use crate::compat::{BadAlloc, vector};
use crate::{
    emitter_h::{UnwindFacts, unwind_facts},
    host_unwind_h::{
        CieDescription, FdeDescription, LsdaScratch, LsdaTypeField, lsda_scratch::Record,
    },
    lowir_instruction_h::kNoId,
    machine_exception_tables_h::{ExceptionCallSite, ExceptionTables},
};

const kDwarfRegs: [u8; 16] = [0, 2, 1, 3, 7, 6, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15];
const kDwarfRsp: u8 = 7;
const kDwarfRbp: u8 = 6;
const kDwarfReturn: u8 = 16;
const DW_CFA_advance_loc: u8 = 0x40;
const DW_CFA_offset: u8 = 0x80;
const DW_CFA_restore: u8 = 0xc0;
const DW_CFA_nop: u8 = 0x00;
const DW_CFA_advance_loc1: u8 = 0x02;
const DW_CFA_advance_loc2: u8 = 0x03;
const DW_CFA_advance_loc4: u8 = 0x04;
const DW_CFA_remember_state: u8 = 0x0a;
const DW_CFA_restore_state: u8 = 0x0b;
const DW_CFA_def_cfa: u8 = 0x0c;
const DW_CFA_def_cfa_register: u8 = 0x0d;
const DW_CFA_def_cfa_offset: u8 = 0x0e;
const DW_CFA_GNU_args_size: u8 = 0x2e;
const kPcrelSdata4: u8 = 0x1b;
const kIndirectPcrelSdata4: u8 = 0x9b;
const kOmit: u8 = 0xff;
const kUleb128: u8 = 0x01;

fn put_uleb(out: &mut Vec<u8>, mut value: u64, bytes: u32) -> Result<(), BadAlloc> {
    let mut written = 0u32;
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        written += 1;
        if value != 0 || written < bytes {
            byte |= 0x80;
        }
        crate::compat::cpp_try!(vector::push(out, byte));
        if !(value != 0 || written < bytes) {
            break;
        }
    }
    Ok(())
}
fn put_sleb(out: &mut Vec<u8>, mut value: i64, bytes: u32) -> Result<(), BadAlloc> {
    let mut written = 0u32;
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        written += 1;
        let done = (value == 0 && byte & 0x40 == 0) || (value == -1 && byte & 0x40 != 0);
        if done && written >= bytes {
            crate::compat::cpp_try!(vector::push(out, byte));
            return Ok(());
        }
        crate::compat::cpp_try!(vector::push(out, byte | 0x80));
    }
}
fn uleb_size(mut value: u64) -> u32 {
    let mut size = 1;
    while value >= 0x80 {
        value >>= 7;
        size += 1;
    }
    size
}
fn sleb_size(mut value: i64) -> u32 {
    let mut size = 1;
    while !(-64..=63).contains(&value) {
        value >>= 7;
        size += 1;
    }
    size
}
fn put32(out: &mut Vec<u8>, value: u32) -> Result<(), BadAlloc> {
    for k in 0..4 {
        crate::compat::cpp_try!(vector::push(out, (value >> (8 * k)) as u8));
    }
    Ok(())
}
fn patch32(out: &mut [u8], at: usize, value: u32) {
    for k in 0..4 {
        out[at + k] = (value >> (8 * k)) as u8;
    }
}
fn finish_entry(out: &mut Vec<u8>, start: usize) -> Result<(), BadAlloc> {
    while !(out.len() - start).is_multiple_of(8) {
        crate::compat::cpp_try!(vector::push(out, DW_CFA_nop));
    }
    let size = (out.len() - start - 4) as u32;
    patch32(out, start, size);
    Ok(())
}
fn initial_cfi(description: &CieDescription, out: &mut Vec<u8>) -> Result<(), BadAlloc> {
    if description.initial {
        vector::push(out, DW_CFA_def_cfa)?;
        let i386 = description.address_bytes == 4;
        put_uleb(out, if i386 { 4 } else { kDwarfRsp.into() }, 0)?;
        put_uleb(out, description.address_bytes.into(), 0)?;
        vector::push(out, DW_CFA_offset | if i386 { 8 } else { kDwarfReturn })?;
        put_uleb(out, 1, 0)?;
    }
    vector::insert_copy(out, &description.initial_rules)
}

struct Cursor<'a> {
    out: &'a mut Vec<u8>,
    at: u32,
}
impl Cursor<'_> {
    fn advance(&mut self, to: u32) -> Result<(), BadAlloc> {
        let delta = to.wrapping_sub(self.at);
        if delta == 0 {
            return Ok(());
        }
        if delta < 0x40 {
            crate::compat::cpp_try!(vector::push(
                self.out,
                (u32::from(DW_CFA_advance_loc) | delta) as u8,
            ));
        } else if delta < 0x100 {
            crate::compat::cpp_try!(vector::push(self.out, DW_CFA_advance_loc1));
            crate::compat::cpp_try!(vector::push(self.out, delta as u8));
        } else if delta < 0x10000 {
            crate::compat::cpp_try!(vector::push(self.out, DW_CFA_advance_loc2));
            crate::compat::cpp_try!(vector::push(self.out, delta as u8));
            crate::compat::cpp_try!(vector::push(self.out, (delta >> 8) as u8));
        } else {
            crate::compat::cpp_try!(vector::push(self.out, DW_CFA_advance_loc4));
            crate::compat::cpp_try!(put32(self.out, delta));
        }
        self.at = to;
        Ok(())
    }
}

pub fn encode_cie(personality: bool, out: &mut Vec<u8>) -> Result<u32, BadAlloc> {
    let description = CieDescription {
        personality,
        lsda_encoding: if personality { 0x1b } else { 0xff },
        ..CieDescription::default()
    };
    encode_cie_description(&description, out)
}

pub fn encode_cie_description(
    description: &CieDescription,
    out: &mut Vec<u8>,
) -> Result<u32, BadAlloc> {
    let personality = description.personality;
    let start = out.len();
    crate::compat::cpp_try!(put32(out, 0));
    crate::compat::cpp_try!(put32(out, 0));
    crate::compat::cpp_try!(vector::push(out, 1));
    let mut augmentation = [0u8; 8];
    let mut length = 0;
    augmentation[length] = b'z';
    length += 1;
    if personality {
        augmentation[length] = b'P';
        length += 1;
    }
    if description.lsda_encoding != 0xff {
        augmentation[length] = b'L';
        length += 1;
    }
    augmentation[length] = b'R';
    length += 1;
    if description.signal {
        augmentation[length] = b'S';
        length += 1;
    }
    for augmentation_entry in augmentation[..length].iter() {
        crate::compat::cpp_try!(vector::push(out, *augmentation_entry));
    }
    crate::compat::cpp_try!(vector::push(out, 0));
    crate::compat::cpp_try!(put_uleb(out, 1, 0));
    crate::compat::cpp_try!(put_sleb(out, -i64::from(description.address_bytes), 0));
    crate::compat::cpp_try!(vector::push(out, description.return_column as u8));
    let mut field = 0;
    crate::compat::cpp_try!(put_uleb(
        out,
        (1 + u32::from(description.lsda_encoding != 0xff)
            + if personality {
                1 + unwind_pointer_bytes(
                    description.personality_encoding,
                    description.address_bytes,
                )
            } else {
                0
            })
        .into(),
        0
    ));
    if personality {
        crate::compat::cpp_try!(vector::push(out, description.personality_encoding));
        field = out.len() as u32;
        for _ in
            0..unwind_pointer_bytes(description.personality_encoding, description.address_bytes)
        {
            crate::compat::cpp_try!(vector::push(out, 0));
        }
    }
    if description.lsda_encoding != 0xff {
        crate::compat::cpp_try!(vector::push(out, description.lsda_encoding));
    }
    crate::compat::cpp_try!(vector::push(out, kPcrelSdata4));
    initial_cfi(description, out)?;
    crate::compat::cpp_try!(finish_entry(out, start));
    Ok(field)
}

pub fn encode_debug_cie(description: &CieDescription, out: &mut Vec<u8>) -> Result<(), BadAlloc> {
    let start = out.len();
    put32(out, 0)?;
    put32(out, u32::MAX)?;
    vector::push(out, 1)?;
    if description.signal {
        vector::push(out, b'S')?;
    }
    vector::push(out, 0)?;
    put_uleb(out, 1, 0)?;
    put_sleb(out, -i64::from(description.address_bytes), 0)?;
    vector::push(out, description.return_column as u8)?;
    initial_cfi(description, out)?;
    finish_entry(out, start)
}

fn encode_frameless_instructions(
    facts: &UnwindFacts,
    lsda: bool,
    out: &mut Vec<u8>,
) -> Result<(), BadAlloc> {
    let mut cursor = Cursor { out, at: 0 };
    let mut prologues = Vec::new();
    crate::compat::cpp_try!(vector::insert_copy(&mut prologues, &facts.prologues));
    if prologues.is_empty() {
        let mut only = unwind_facts::Prologue {
            start: 0,
            reserve_end: facts.reserve_end,
            save_end: [0; 13],
        };
        let mut k = 0;
        while k < facts.saves.len() && k < 13 {
            only.save_end[k] = facts.saves[k].end;
            k += 1;
        }
        crate::compat::cpp_try!(vector::push(&mut prologues, only));
    }
    // Explicit cursor receiver retains the source lambda and ends each mutable
    // borrow before the epilogue/body-event closures demand that same cursor.
    let prologue = |cursor: &mut Cursor<'_>,
                    at: &unwind_facts::Prologue,
                    later: bool|
     -> Result<u32, BadAlloc> {
        if later {
            crate::compat::cpp_try!(cursor.advance(at.start));
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, 8, 0));
            for save in &facts.saves {
                crate::compat::cpp_try!(vector::push(
                    cursor.out,
                    DW_CFA_restore | kDwarfRegs[save.reg as usize],
                ));
            }
        }
        let mut below = 8u32;
        let mut k = 0;
        while k < facts.saves.len() && k < 13 {
            let save = &facts.saves[k];
            crate::compat::cpp_try!(cursor.advance(at.save_end[k]));
            below = below.wrapping_add(8);
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, below.into(), 0));
            crate::compat::cpp_try!(vector::push(
                cursor.out,
                DW_CFA_offset | kDwarfRegs[save.reg as usize],
            ));
            crate::compat::cpp_try!(put_uleb(
                cursor.out,
                (16i32.wrapping_sub(save.offset) as u32 / 8).into(),
                0,
            ));
            k += 1;
        }
        below = below.wrapping_add(facts.reserve);
        if facts.reserve != 0 {
            crate::compat::cpp_try!(cursor.advance(at.reserve_end));
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, below.into(), 0));
        }
        Ok(below)
    };
    let body = crate::compat::cpp_try!(prologue(&mut cursor, &prologues[0], false));
    let mut next_prologue = 1;
    // Explicit cursor parameter keeps the source's shared lambda captures from
    // becoming simultaneous mutable Rust borrows. Calls and state stay ordered.
    let epilogue = |cursor: &mut Cursor<'_>,
                    pop_end: &[u32; 13],
                    released_end: u32,
                    ret_end: u32,
                    thunk_capture: u32,
                    more: bool|
     -> Result<(), BadAlloc> {
        if body == 8 && thunk_capture == 0 {
            return Ok(());
        }
        if more {
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_remember_state));
        }
        let mut at = body;
        if facts.reserve != 0 {
            crate::compat::cpp_try!(cursor.advance(released_end));
            at = at.wrapping_sub(facts.reserve);
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, at.into(), 0));
        }
        for k in (0..facts.saves.len()).rev() {
            let popped = facts.saves.len() - 1 - k;
            crate::compat::cpp_try!(cursor.advance(pop_end[popped]));
            at = at.wrapping_sub(8);
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, at.into(), 0));
            crate::compat::cpp_try!(vector::push(
                cursor.out,
                DW_CFA_restore | kDwarfRegs[facts.saves[k].reg as usize],
            ));
        }
        if thunk_capture != 0 {
            crate::compat::cpp_try!(cursor.advance(thunk_capture));
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, 16, 0));
        }
        if more {
            crate::compat::cpp_try!(cursor.advance(ret_end));
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_restore_state));
        }
        Ok(())
    };
    let mut next_adjust = 0;
    let mut next_call = 0;
    let mut args = 0;
    let mut body_events = |cursor: &mut Cursor<'_>, before: u32| -> Result<(), BadAlloc> {
        loop {
            while next_call < facts.calls.len() {
                let call = &facts.calls[next_call];
                if lsda
                    && call.landing != 0
                    && call.args != args
                    && (facts.ret_end == 0 || call.begin < facts.ret_end)
                {
                    break;
                }
                next_call += 1;
            }
            let adjust = if next_adjust < facts.adjusts.len() {
                facts.adjusts[next_adjust].end
            } else {
                u32::MAX
            };
            let call = if next_call < facts.calls.len() {
                facts.calls[next_call].begin
            } else {
                u32::MAX
            };
            let entered = if next_prologue < prologues.len() {
                prologues[next_prologue].start
            } else {
                u32::MAX
            };
            if adjust >= before && call >= before && entered >= before {
                return Ok(());
            }
            if entered <= adjust && entered <= call {
                let at = next_prologue;
                next_prologue += 1;
                crate::compat::cpp_try!(prologue(cursor, &prologues[at], true));
            } else if adjust <= call {
                crate::compat::cpp_try!(cursor.advance(adjust));
                crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
                crate::compat::cpp_try!(put_uleb(
                    cursor.out,
                    body.wrapping_add(facts.adjusts[next_adjust].args).into(),
                    0,
                ));
                next_adjust += 1;
            } else {
                crate::compat::cpp_try!(cursor.advance(call));
                crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_GNU_args_size));
                crate::compat::cpp_try!(put_uleb(
                    cursor.out,
                    facts.calls[next_call].args.into(),
                    0,
                ));
                args = facts.calls[next_call].args;
                next_call += 1;
            }
        }
    };
    for r in 0..facts.returns.len() + usize::from(facts.ret_end != 0) {
        let shared = r == facts.returns.len();
        let pop_end = if shared {
            &facts.pop_end
        } else {
            &facts.returns[r].pop_end
        };
        let released_end = if shared {
            facts.leave_end
        } else {
            facts.returns[r].leave_end
        };
        crate::compat::cpp_try!(body_events(
            &mut cursor,
            if facts.reserve != 0 || facts.saves.is_empty() {
                released_end
            } else {
                pop_end[0]
            },
        ));
        let end = if shared {
            facts.ret_end
        } else {
            facts.returns[r].ret_end
        };
        crate::compat::cpp_try!(epilogue(
            &mut cursor,
            pop_end,
            released_end,
            end,
            if shared {
                0
            } else {
                facts.returns[r].thunk_capture
            },
            facts.size > end,
        ));
    }
    if facts.ret_end == 0 {
        crate::compat::cpp_try!(body_events(&mut cursor, u32::MAX));
    }
    Ok(())
}

pub fn encode_frame_instructions(
    facts: &UnwindFacts,
    lsda: bool,
    out: &mut Vec<u8>,
) -> Result<(), BadAlloc> {
    if facts.frameless {
        crate::compat::cpp_try!(encode_frameless_instructions(facts, lsda, out));
        return Ok(());
    }
    let mut cursor = Cursor { out, at: 0 };
    if facts.frame_end == 0 {
        return Ok(());
    }
    crate::compat::cpp_try!(cursor.advance(facts.push_end));
    crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
    crate::compat::cpp_try!(put_uleb(cursor.out, 16, 0));
    crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_offset | kDwarfRbp));
    crate::compat::cpp_try!(put_uleb(cursor.out, 2, 0));
    crate::compat::cpp_try!(cursor.advance(facts.frame_end));
    crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_register));
    crate::compat::cpp_try!(put_uleb(cursor.out, kDwarfRbp.into(), 0));
    for save in &facts.saves {
        crate::compat::cpp_try!(cursor.advance(save.end));
        crate::compat::cpp_try!(vector::push(
            cursor.out,
            DW_CFA_offset | kDwarfRegs[save.reg as usize],
        ));
        crate::compat::cpp_try!(put_uleb(
            cursor.out,
            (16i32.wrapping_sub(save.offset) as u32 / 8).into(),
            0,
        ));
    }
    let epilogue = |cursor: &mut Cursor<'_>,
                    leave_end: u32,
                    ret_end: u32,
                    thunk_capture: u32,
                    more: bool|
     -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(cursor.advance(leave_end));
        if more {
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_remember_state));
        }
        crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa));
        crate::compat::cpp_try!(put_uleb(cursor.out, kDwarfRsp.into(), 0));
        crate::compat::cpp_try!(put_uleb(cursor.out, 8, 0));
        crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_restore | kDwarfRbp));
        for save in &facts.saves {
            crate::compat::cpp_try!(vector::push(
                cursor.out,
                DW_CFA_restore | kDwarfRegs[save.reg as usize],
            ));
        }
        if thunk_capture != 0 {
            crate::compat::cpp_try!(cursor.advance(thunk_capture));
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_def_cfa_offset));
            crate::compat::cpp_try!(put_uleb(cursor.out, 16, 0));
        }
        if more {
            crate::compat::cpp_try!(cursor.advance(ret_end));
            crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_restore_state));
        }
        Ok(())
    };
    let mut args = 0;
    let mut next_return = 0;
    for call in &facts.calls {
        while next_return < facts.returns.len()
            && facts.returns[next_return].leave_end <= call.begin
        {
            crate::compat::cpp_try!(epilogue(
                &mut cursor,
                facts.returns[next_return].leave_end,
                facts.returns[next_return].ret_end,
                facts.returns[next_return].thunk_capture,
                facts.size > facts.returns[next_return].ret_end,
            ));
            next_return += 1;
        }
        if !lsda
            || call.landing == 0
            || call.args == args
            || (facts.ret_end != 0 && call.begin >= facts.ret_end)
        {
            continue;
        }
        crate::compat::cpp_try!(cursor.advance(call.begin));
        crate::compat::cpp_try!(vector::push(cursor.out, DW_CFA_GNU_args_size));
        crate::compat::cpp_try!(put_uleb(cursor.out, call.args.into(), 0));
        args = call.args;
    }
    while next_return < facts.returns.len() {
        crate::compat::cpp_try!(epilogue(
            &mut cursor,
            facts.returns[next_return].leave_end,
            facts.returns[next_return].ret_end,
            facts.returns[next_return].thunk_capture,
            facts.size > facts.returns[next_return].ret_end,
        ));
        next_return += 1;
    }
    if facts.ret_end != 0 {
        crate::compat::cpp_try!(epilogue(
            &mut cursor,
            facts.leave_end,
            facts.ret_end,
            0,
            facts.size > facts.ret_end,
        ));
    }
    Ok(())
}

pub fn unwind_pointer_bytes(encoding: u8, address_bytes: u8) -> u32 {
    if encoding == 0xff {
        return 0;
    }
    let format = encoding & 15;
    if format == 0 {
        u32::from(address_bytes)
    } else if format == 4 || format == 12 {
        8
    } else if format == 3 || format == 11 {
        4
    } else {
        0
    }
}

pub fn encode_fde(
    cie: u32,
    code_bytes: u32,
    lsda: bool,
    (instructions, count): (&[u8], usize),
    out: &mut Vec<u8>,
    pc_field: &mut u32,
    lsda_field: &mut u32,
) -> Result<(), BadAlloc> {
    let description = FdeDescription {
        cie,
        code_bytes,
        lsda_encoding: if lsda { 0x1b } else { 0xff },
        ..FdeDescription::default()
    };
    encode_fde_description(&description, instructions, count, out, pc_field, lsda_field)
}

pub fn encode_fde_description(
    description: &FdeDescription,
    instructions: &[u8],
    count: usize,
    out: &mut Vec<u8>,
    pc_field: &mut u32,
    lsda_field: &mut u32,
) -> Result<(), BadAlloc> {
    let start = out.len();
    crate::compat::cpp_try!(put32(out, 0));
    crate::compat::cpp_try!(put32(
        out,
        out.len().wrapping_sub(description.cie as usize) as u32
    ));
    *pc_field = out.len() as u32;
    crate::compat::cpp_try!(put32(out, 0));
    crate::compat::cpp_try!(put32(out, description.code_bytes));
    let lsda_bytes = unwind_pointer_bytes(description.lsda_encoding, description.address_bytes);
    crate::compat::cpp_try!(put_uleb(out, lsda_bytes.into(), 0));
    *lsda_field = 0;
    if description.lsda_encoding != 0xff {
        *lsda_field = out.len() as u32;
        for _ in 0..lsda_bytes {
            crate::compat::cpp_try!(vector::push(out, 0));
        }
    }
    crate::compat::cpp_try!(vector::insert_copy(out, &instructions[..count]));
    crate::compat::cpp_try!(finish_entry(out, start));
    Ok(())
}

pub fn encode_debug_fde(
    code_bytes: u32,
    instructions: &[u8],
    count: usize,
    out: &mut Vec<u8>,
    address_bytes: u8,
) -> Result<u32, BadAlloc> {
    let start = out.len();
    put32(out, 0)?;
    let cie_field = out.len() as u32;
    put32(out, 0)?;
    put32(out, 0)?;
    if address_bytes == 8 {
        put32(out, 0)?;
    }
    put32(out, code_bytes)?;
    if address_bytes == 8 {
        put32(out, 0)?;
    }
    vector::insert_copy(out, &instructions[..count])?;
    finish_entry(out, start)?;
    Ok(cie_field)
}

pub fn encode_lsda(
    calls: &[ExceptionCallSite],
    pads: &[u32],
    eh: &ExceptionTables,
    out: &mut Vec<u8>,
    types: &mut Vec<LsdaTypeField>,
    scratch: &mut LsdaScratch,
) -> Result<bool, BadAlloc> {
    let used = &mut scratch.used;
    crate::compat::cpp_try!(vector::assign(used, eh.landings.len(), 0));
    let mut landed = false;
    for call in calls {
        if call.landing != 0 {
            used[(call.landing - 1) as usize] = 1;
            landed = true;
        }
    }
    if !landed {
        return Ok(false);
    }
    let records = &mut scratch.records;
    records.clear();
    crate::compat::cpp_try!(scratch.index.clear_expected(eh.filters.len()));
    let index = &mut scratch.index;
    let first = &mut scratch.first;
    crate::compat::cpp_try!(vector::assign(first, eh.landings.len(), 0));
    let mut typed = false;
    for l in 0..eh.landings.len() {
        let landing = &eh.landings[l];
        if used[l] == 0
            || landing.count == 0
            || (landing.count == 1 && eh.filters[landing.first as usize] == 0)
        {
            continue;
        }
        let mut next = 0;
        for c in (0..landing.count).rev() {
            let filter = eh.filters[landing.first.wrapping_add(c) as usize];
            typed = typed || filter != 0;
            let key = (u64::from(filter as u32) << 32) | u64::from(next);
            let known = index.find_mut(&key).copied();
            if let Some(value) = known {
                next = value;
            } else {
                crate::compat::cpp_try!(vector::push(records, Record { filter, next }));
                next = records.len() as u32;
                crate::compat::cpp_try!(index.insert(&key, &next));
            }
        }
        first[l] = next;
    }
    let position = &mut scratch.position;
    let size = &mut scratch.size;
    crate::compat::cpp_try!(vector::assign(position, records.len(), 0));
    crate::compat::cpp_try!(vector::assign(size, records.len(), 0));
    for r in 0..records.len() {
        size[r] = sleb_size(records[r].filter.into()) + 1;
    }
    let displacement = |position: &[u32], r: usize| -> i64 {
        if records[r].next == 0 {
            0
        } else {
            i64::from(position[(records[r].next - 1) as usize])
                - i64::from(position[r].wrapping_add(sleb_size(records[r].filter.into())))
        }
    };
    let mut changed = true;
    while changed {
        changed = false;
        let mut at = 0u32;
        for r in 0..records.len() {
            position[r] = at;
            at = at.wrapping_add(size[r]);
        }
        for r in 0..records.len() {
            let needed = sleb_size(records[r].filter.into()) + sleb_size(displacement(position, r));
            if needed > size[r] {
                size[r] = needed;
                changed = true;
            }
        }
    }
    let rest = &mut scratch.rest;
    let sites = &mut scratch.sites;
    rest.clear();
    sites.clear();
    let mut open: Option<&ExceptionCallSite> = None;
    let mut open_end = 0u32;
    let flush = |sites: &mut Vec<u8>,
                 open: Option<&ExceptionCallSite>,
                 open_end: u32|
     -> Result<(), BadAlloc> {
        let Some(open) = open else {
            return Ok(());
        };
        crate::compat::cpp_try!(put_uleb(sites, open.begin.into(), 0));
        crate::compat::cpp_try!(put_uleb(sites, open_end.wrapping_sub(open.begin).into(), 0,));
        crate::compat::cpp_try!(put_uleb(
            sites,
            if open.landing == 0 {
                0
            } else {
                pads[(open.landing - 1) as usize].into()
            },
            0,
        ));
        let record = if open.landing == 0 {
            0
        } else {
            first[(open.landing - 1) as usize]
        };
        crate::compat::cpp_try!(put_uleb(
            sites,
            if record == 0 {
                0
            } else {
                position[(record - 1) as usize].wrapping_add(1).into()
            },
            0,
        ));
        Ok(())
    };
    for call in calls {
        if open.is_some_and(|open| open.landing == call.landing) {
            open_end = call.end;
            continue;
        }
        crate::compat::cpp_try!(flush(sites, open, open_end));
        open = Some(call);
        open_end = call.end;
    }
    crate::compat::cpp_try!(flush(sites, open, open_end));
    crate::compat::cpp_try!(vector::push(rest, kUleb128));
    crate::compat::cpp_try!(put_uleb(rest, sites.len() as u64, 0));
    crate::compat::cpp_try!(vector::insert_copy(rest, sites));
    for r in 0..records.len() {
        crate::compat::cpp_try!(put_sleb(rest, records[r].filter.into(), 0));
        crate::compat::cpp_try!(put_sleb(
            rest,
            displacement(position, r),
            size[r] - sleb_size(records[r].filter.into()),
        ));
    }
    let entries = if typed { eh.types.len() as u32 } else { 0 };
    let start = out.len();
    crate::compat::cpp_try!(vector::push(out, kOmit));
    if entries == 0 && (!typed || eh.specs.is_empty()) {
        crate::compat::cpp_try!(vector::push(out, kOmit));
        crate::compat::cpp_try!(vector::insert_copy(out, rest));
        return Ok(true);
    }
    let mut base_bytes = 1u32;
    let (padding, base) = loop {
        let before_table = 2 + base_bytes as u64 + rest.len() as u64;
        let padding = ((4 - before_table % 4) % 4) as u32;
        let base = rest.len() as u64 + u64::from(padding) + 4 * u64::from(entries);
        if uleb_size(base) <= base_bytes {
            break (padding, base);
        }
        base_bytes = uleb_size(base);
    };
    crate::compat::cpp_try!(vector::push(out, kIndirectPcrelSdata4));
    crate::compat::cpp_try!(put_uleb(out, base, base_bytes));
    crate::compat::cpp_try!(vector::insert_copy(out, rest));
    crate::compat::cpp_try!(vector::resize(out, out.len() + padding as usize, 0));
    let table = out.len();
    crate::compat::cpp_try!(vector::resize(out, out.len() + 4 * entries as usize, 0));
    crate::compat::cpp_try!(vector::insert_copy(out, &eh.specs));
    for k in 1..=entries {
        let r#type = eh.types[(k - 1) as usize];
        if r#type != kNoId {
            crate::compat::cpp_try!(vector::push(
                types,
                LsdaTypeField {
                    offset: (table + 4 * (entries - k) as usize - start) as u32,
                    r#type,
                },
            ));
        }
    }
    Ok(true)
}
