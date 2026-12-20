use super::block_placement_h::block_frequencies_scoped;
use super::frame_layout_h::{FrameObject, FrameObjectIndex};
use super::lowir_instruction_h::kNoId;
use super::lowir_types_h::TypeKind;
use super::mir_h::*;
use super::type_kinds_h::register_bytes;
use crate::compat::{
    BadAlloc,
    sort::{self, ByteRangeOrder},
    stable_sort, vector,
};

fn frame_operand(op: &Operand) -> bool {
    op.kind == OperandKind::Mem
        && op.symbol == kNoId
        && (op.reg == kFrame || op.index == kFrame)
        && op.disp <= 0
}

/// Whether the dead-store liveness step can change anything for `inst`: it
/// returns at once for a Nop, merges a landing only for a throwing
/// instruction, and otherwise acts on frame operands alone. Testing this at
/// the call keeps the step's frame set-up off the common instruction that
/// names no frame slot; the step itself is unchanged.
#[inline(always)]
fn frame_step_applies(inst: &Inst) -> bool {
    if inst.opcode() == Op::Nop {
        return false;
    }
    if inst.eh != 0 {
        return true;
    }
    for k in 0..inst.nops as usize {
        if frame_operand(&inst.ops[k]) {
            return true;
        }
    }
    false
}

fn plain_frame_access(inst: &Inst, k: usize) -> Option<(bool, bool)> {
    match inst.opcode() {
        Op::Cmp | Op::Test => Some((true, false)),
        Op::Load | Op::Cmov | Op::Imul => (k == 1).then_some((true, false)),
        Op::FAdd | Op::FSub | Op::FMul | Op::FDiv | Op::FCmp
            if matches!(inst.r#type, TypeKind::F32 | TypeKind::F64) =>
        {
            (k == 1).then_some((true, false))
        }
        Op::Store => (k == 0).then_some((false, true)),
        Op::FMov => Some(if k == 0 { (false, true) } else { (true, false) }),
        Op::CopyBytes if inst.flags & MF_COPY_DYNAMIC.0 == 0 => {
            Some(if k == 0 { (false, true) } else { (true, false) })
        }
        Op::ZeroBytes if inst.flags & MF_COPY_DYNAMIC.0 == 0 => (k == 0).then_some((false, true)),
        Op::Add | Op::Sub | Op::And | Op::Or | Op::Xor | Op::Adc | Op::Sbb => {
            Some(if k == 0 { (true, true) } else { (true, false) })
        }
        _ => None,
    }
}

fn byte_mask(offset: u32, bytes: u32) -> u64 {
    if offset >= 64 || bytes == 0 {
        return 0;
    }
    let width = bytes.min(64 - offset);
    let bits = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    bits << offset
}

fn access_bytes<const WORD_BYTES: u32>(inst: &Inst) -> u32 {
    let op = inst.opcode();
    if (op == Op::CopyBytes || op == Op::ZeroBytes) && inst.flags & MF_COPY_DYNAMIC.0 == 0 {
        return inst.aux;
    }
    if op == Op::Lea {
        return 1;
    }
    if op == Op::Cmov {
        return WORD_BYTES;
    }
    if inst.r#type == TypeKind::Void {
        return if matches!(
            op,
            Op::Load
                | Op::Store
                | Op::Cmp
                | Op::Test
                | Op::Add
                | Op::Sub
                | Op::And
                | Op::Or
                | Op::Xor
                | Op::Adc
                | Op::Sbb
                | Op::Imul
                | Op::FMov
        ) {
            WORD_BYTES
        } else {
            1
        };
    }
    if inst.r#type == TypeKind::F80 {
        return 10;
    }
    if op == Op::FMov && (inst.r#type == TypeKind::I128 || inst.r#type == TypeKind::V128) {
        return 16;
    }
    if WORD_BYTES == 4 && (inst.r#type == TypeKind::Ptr || inst.r#type == TypeKind::I64) {
        return 4;
    }
    register_bytes(inst.r#type)
}

fn align_up(value: u32, align: u32) -> u32 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

fn add_successors(f: &Function, inst: &Inst, out: &mut Vec<u32>) -> Result<(), BadAlloc> {
    let op = inst.opcode();
    if (op == Op::Jcc || op == Op::Jmp) && inst.ops[0].kind == OperandKind::Label {
        vector::push(out, inst.ops[0].symbol)?;
    } else if op == Op::WideCmpBranch {
        vector::push(out, inst.ops[2].symbol)?;
        vector::push(out, inst.aux)?;
    } else if op == Op::JumpTable {
        for k in inst.aux..inst.aux.wrapping_add(inst.aux2) {
            vector::push(out, f.jump_targets[k as usize])?;
        }
    }
    Ok(())
}
#[inline(always)]
fn find_frame_object(index: &ByteRangeOrder<'_>, disp: i32) -> u32 {
    let Some((rank, object)) = index.predecessor(disp) else {
        return kNoId;
    };
    if (disp as i64) < object.offset as i64 + object.bytes as i64 {
        index.indices()[rank]
    } else {
        kNoId
    }
}

impl<'a> FrameObjectIndex<'a> {
    pub fn new(objects: &'a Vec<FrameObject>) -> Result<Self, BadAlloc> {
        let mut order_ =
            crate::compat::cpp_try!(ByteRangeOrder::with_slots(objects, objects.len()));
        order_.order_by_offset();
        Ok(Self { order_ })
    }

    pub fn find(&self, disp: i32) -> u32 {
        find_frame_object(&self.order_, disp)
    }
}

fn tracked_frame_objects_at_width<const WORD_BYTES: u32>(
    f: &Function,
    index: &FrameObjectIndex,
) -> Result<Vec<u8>, BadAlloc> {
    let objects = index.objects();
    let mut tracked = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut tracked, objects.len(), 1u8));
    let untrack = |disp: i32, tracked: &mut Vec<u8>| {
        let o = index.find(disp);
        if o != kNoId {
            tracked[o as usize] = 0;
        }
    };
    if f.scratch_bytes != 0 {
        untrack(f.scratch_offset, &mut tracked);
    }
    if f.eh.slot < 0 {
        untrack(f.eh.slot, &mut tracked);
    }
    for inst in &f.insts {
        let mut k = 0usize;
        while k < inst.nops as usize && inst.opcode() != Op::Nop {
            let operand = &inst.ops[k];
            if !frame_operand(operand) {
                k += 1;
                continue;
            }
            let direct = operand.index == kNoReg && operand.reg == kFrame;
            let mut plain = false;
            match inst.opcode() {
                Op::Load | Op::Store | Op::Cmp | Op::Test | Op::FMov => plain = true,
                Op::CopyBytes | Op::ZeroBytes => plain = inst.flags & MF_COPY_DYNAMIC.0 == 0,
                _ => {}
            }
            let o = index.find(operand.disp);
            if o == kNoId
                || !direct
                || !plain
                || operand.disp as i64 + access_bytes::<WORD_BYTES>(inst) as i64
                    > objects[o as usize].offset as i64 + objects[o as usize].bytes as i64
            {
                untrack(operand.disp, &mut tracked);
                // An address at a boundary can denote either the next object's
                // start or the previous object's one-past pointer. Both escape,
                // including when the frame's last object ends at zero.
                if (!direct || inst.opcode() == Op::Lea) && operand.disp > i32::MIN {
                    untrack(operand.disp - 1, &mut tracked);
                }
            }
            k += 1;
        }
    }
    Ok(tracked)
}

pub fn tracked_frame_objects(f: &Function, index: &FrameObjectIndex) -> Result<Vec<u8>, BadAlloc> {
    if f.word_bytes == 4 {
        tracked_frame_objects_at_width::<4>(f, index)
    } else {
        tracked_frame_objects_at_width::<8>(f, index)
    }
}

fn drop_dead_frame_stores_at_width<const WORD_BYTES: u32>(
    f: &mut Function,
    objects: &Vec<FrameObject>,
) -> Result<u32, BadAlloc> {
    if objects.is_empty() || f.stack_size == 0 || f.variadic || f.eh_records_pushed {
        return Ok(0);
    }
    let n = objects.len() as u32;
    let index = crate::compat::cpp_try!(FrameObjectIndex::new(objects));
    let find = |disp| index.find(disp);
    let tracked = crate::compat::cpp_try!(tracked_frame_objects_at_width::<WORD_BYTES>(f, &index));
    let mut base = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut base, n as usize, 0u32));
    let mut bytes = 0u32;
    for k in 0..n {
        if tracked[k as usize] != 0 {
            base[k as usize] = bytes;
            bytes = bytes.wrapping_add(objects[k as usize].bytes);
        }
    }
    if bytes == 0 {
        return Ok(0);
    }
    let words = bytes.wrapping_add(63) / 64;
    let blocks = f.blocks.len() as u32;
    // Bound scratch and convergence work before considering any rewrite.
    if blocks as u64 * words as u64 > 1u64 << 20 {
        return Ok(0);
    }
    for inst in &f.insts {
        if inst.eh != 0
            && (inst.eh as usize > f.eh.landings.len()
                || f.eh.landings[(inst.eh - 1) as usize].pad >= blocks)
        {
            return Ok(0);
        }
    }
    let mut live_in = Vec::new();
    vector::resize(&mut live_in, blocks as usize * words as usize, 0u64)?;
    let range = |op: &Operand, count: u32, first: &mut u32, past: &mut u32| {
        if !frame_operand(op) {
            return false;
        }
        let o = find(op.disp);
        if o == kNoId || tracked[o as usize] == 0 {
            return false;
        }
        *first = base[o as usize].wrapping_add((op.disp - objects[o as usize].offset) as u32);
        *past = first.wrapping_add(count);
        true
    };
    let any = |live: &Vec<u64>, first: u32, past: u32| {
        for i in first..past {
            if (live[(i / 64) as usize] >> (i % 64)) & 1 != 0 {
                return true;
            }
        }
        false
    };
    let set = |live: &mut Vec<u64>, first: u32, past: u32, on: bool| {
        for i in first..past {
            if on {
                live[(i / 64) as usize] |= 1u64 << (i % 64);
            } else {
                live[(i / 64) as usize] &= !(1u64 << (i % 64));
            }
        }
    };
    let step = |inst: &mut Inst,
                live: &mut Vec<u64>,
                rewrite: bool,
                dropped: &mut u32,
                live_in: &[u64]| {
        let op = inst.opcode();
        if op == Op::Nop {
            return;
        }
        // Merge the landing at the throwing instruction, before later
        // normal-path overwrites can kill its live bytes.
        if inst.eh != 0 {
            let pad = f.eh.landings[(inst.eh - 1) as usize].pad as usize * words as usize;
            for w in 0..words {
                live[w as usize] |= live_in[pad + w as usize];
            }
        }
        let mut first = 0;
        let mut past = 0;
        let writes = inst.nops > 0
            && frame_operand(&inst.ops[0])
            && (op == Op::Store || op == Op::CopyBytes || op == Op::ZeroBytes || op == Op::FMov);
        if writes
            && range(
                &inst.ops[0],
                access_bytes::<WORD_BYTES>(inst),
                &mut first,
                &mut past,
            )
        {
            if inst.flags & MF_VOLATILE.0 == 0 && !any(live, first, past) {
                if rewrite {
                    inst.op = Op::Nop;
                    inst.nops = 0;
                    *dropped = dropped.wrapping_add(1);
                }
                return;
            }
            set(live, first, past, false);
        }
        let stores = inst.nops > 0
            && inst.ops[0].kind == OperandKind::Mem
            && (op == Op::Store || op == Op::CopyBytes || op == Op::ZeroBytes || op == Op::FMov);
        for k in usize::from(stores)..inst.nops as usize {
            if frame_operand(&inst.ops[k])
                && range(
                    &inst.ops[k],
                    access_bytes::<WORD_BYTES>(inst),
                    &mut first,
                    &mut past,
                )
            {
                set(live, first, past, true);
            }
        }
    };
    let mut next = Vec::new();
    let mut next_first = Vec::new();
    vector::resize(&mut next_first, blocks.wrapping_add(1) as usize, 0u32)?;
    for b in 0..blocks {
        next_first[b as usize] = next.len() as u32;
        let block = &f.blocks[b as usize];
        for i in block.first..block.first.wrapping_add(block.count) {
            add_successors(f, &f.insts[i as usize], &mut next)?;
        }
    }
    next_first[blocks as usize] = next.len() as u32;
    let mut live = Vec::new();
    vector::resize(&mut live, words as usize, 0u64)?;
    let live_out = |b: usize, live: &mut [u64], live_in: &[u64]| {
        live.fill(0);
        for k in next_first[b]..next_first[b + 1] {
            if next[k as usize] >= blocks {
                continue;
            }
            let start = next[k as usize] as usize * words as usize;
            for w in 0..words as usize {
                live[w] |= live_in[start + w];
            }
        }
    };
    let mut dropped = 0u32;
    let mut work = 0u64;
    let budget = 64u64.wrapping_mul(
        (f.insts.len() as u64)
            .wrapping_add(blocks as u64)
            .wrapping_add(bytes as u64),
    );
    let mut changed = true;
    while changed {
        changed = false;
        for b in (0..blocks).rev() {
            let b = b as usize;
            work = work.wrapping_add(
                (words as u64)
                    .wrapping_mul(
                        3u32.wrapping_add(next_first[b + 1])
                            .wrapping_sub(next_first[b]) as u64,
                    )
                    .wrapping_add(f.blocks[b].count as u64),
            );
            if work > budget {
                return Ok(0);
            }
            live_out(b, &mut live, &live_in);
            let block = &f.blocks[b];
            for i in (block.first..block.first.wrapping_add(block.count)).rev() {
                work = work.wrapping_add(if f.insts[i as usize].eh != 0 {
                    words as u64
                } else {
                    0
                });
                if frame_step_applies(&f.insts[i as usize]) {
                    step(
                        &mut f.insts[i as usize],
                        &mut live,
                        false,
                        &mut dropped,
                        &live_in,
                    );
                }
            }
            let start = b * words as usize;
            let row = &mut live_in[start..start + words as usize];
            if live != row {
                row.copy_from_slice(&live);
                changed = true;
            }
        }
    }
    for b in 0..blocks {
        live_out(b as usize, &mut live, &live_in);
        let block = &f.blocks[b as usize];
        for i in (block.first..block.first.wrapping_add(block.count)).rev() {
            if frame_step_applies(&f.insts[i as usize]) {
                step(
                    &mut f.insts[i as usize],
                    &mut live,
                    true,
                    &mut dropped,
                    &live_in,
                );
            }
        }
    }
    Ok(dropped)
}

pub fn drop_dead_frame_stores(
    f: &mut Function,
    objects: &Vec<FrameObject>,
) -> Result<u32, BadAlloc> {
    if f.word_bytes == 4 {
        drop_dead_frame_stores_at_width::<4>(f, objects)
    } else {
        drop_dead_frame_stores_at_width::<8>(f, objects)
    }
}

const kSharedObjects: u32 = 2048;
const kSharingSweeps: u32 = 24;
#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
enum FrameAccessKind {
    Read,
    Write,
    PartWrite,
    Landing,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct FrameAccess {
    kind: FrameAccessKind,
    index: u32,
    offset: u32,
    bytes: u32,
}
#[derive(Default)]
struct FrameScan {
    whole: Vec<u8>,
    extent: Vec<u32>,
    read_mask: Vec<u64>,
    first: Vec<u32>,
    next: Vec<u32>,
    next_first: Vec<u32>,
    accesses: Vec<FrameAccess>,
    conflicts: Vec<(u32, u32)>,
}
impl Drop for FrameScan {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.conflicts));
        drop(std::mem::take(&mut self.accesses));
        drop(std::mem::take(&mut self.next_first));
        drop(std::mem::take(&mut self.next));
        drop(std::mem::take(&mut self.first));
        drop(std::mem::take(&mut self.read_mask));
        drop(std::mem::take(&mut self.extent));
        drop(std::mem::take(&mut self.whole));
    }
}
fn scan_frame<const WORD_BYTES: u32>(
    f: &Function,
    index: &FrameObjectIndex,
    scan: &mut FrameScan,
    o2_plus: bool,
) -> Result<bool, BadAlloc> {
    let objects = index.objects();
    let blocks = f.blocks.len() as u32;
    let end_of = |o: u32| objects[o as usize].offset as i64 + objects[o as usize].bytes as i64;
    let leave = |disp: i32, whole: &mut Vec<u8>| {
        let o = index.find(disp);
        if o != kNoId {
            whole[o as usize] = 0;
        }
    };
    if f.scratch_bytes != 0 {
        leave(f.scratch_offset, &mut scan.whole);
    }
    if f.eh.slot < 0 {
        leave(f.eh.slot, &mut scan.whole);
    }
    for local in &f.debug_slots {
        if local.offset < 0 {
            leave(local.offset, &mut scan.whole);
        }
    }
    for b in 0..blocks {
        scan.first[b as usize] = scan.accesses.len() as u32;
        scan.next_first[b as usize] = scan.next.len() as u32;
        let block = &f.blocks[b as usize];
        for i in block.first..block.first.wrapping_add(block.count) {
            let inst = &f.insts[i as usize];
            let op = inst.opcode();
            if op == Op::Nop {
                continue;
            }
            add_successors(f, inst, &mut scan.next)?;
            for k in (0..inst.nops as usize).rev() {
                let operand = &inst.ops[k];
                if !frame_operand(operand) {
                    continue;
                }
                let direct = operand.index == kNoReg && operand.reg == kFrame;
                let access = if o2_plus {
                    plain_frame_access(inst, k)
                } else {
                    match op {
                        Op::Cmp | Op::Test => Some((true, false)),
                        Op::Load => (k == 1).then_some((true, false)),
                        Op::Store => (k == 0).then_some((false, true)),
                        Op::FMov => Some(if k == 0 { (false, true) } else { (true, false) }),
                        Op::CopyBytes if inst.flags & MF_COPY_DYNAMIC.0 == 0 => {
                            Some(if k == 0 { (false, true) } else { (true, false) })
                        }
                        Op::ZeroBytes if inst.flags & MF_COPY_DYNAMIC.0 == 0 => {
                            (k == 0).then_some((false, true))
                        }
                        _ => None,
                    }
                };
                let o = index.find(operand.disp);
                let bytes = access_bytes::<WORD_BYTES>(inst);
                let Some((reads, writes)) = access else {
                    leave(operand.disp, &mut scan.whole);
                    if (!direct || op == Op::Lea) && operand.disp > i32::MIN {
                        leave(operand.disp - 1, &mut scan.whole);
                    }
                    continue;
                };
                if o == kNoId || !direct {
                    leave(operand.disp, &mut scan.whole);
                    if !direct && operand.disp > i32::MIN {
                        leave(operand.disp - 1, &mut scan.whole);
                    }
                    continue;
                }
                let mut at = end_of(o);
                while at < operand.disp as i64 + bytes as i64 {
                    let past = index.find(at as i32);
                    scan.whole[o as usize] = 0;
                    if past == kNoId {
                        at += 1;
                        continue;
                    }
                    scan.whole[past as usize] = 0;
                    at = end_of(past);
                }
                if (!o2_plus && operand.disp != objects[o as usize].offset)
                    || inst.flags & MF_VOLATILE.0 != 0
                {
                    scan.whole[o as usize] = 0;
                }
                if scan.whole[o as usize] == 0 {
                    continue;
                }
                let offset = (operand.disp - objects[o as usize].offset) as u32;
                if reads {
                    scan.extent[o as usize] =
                        scan.extent[o as usize].max(offset.wrapping_add(bytes));
                    if o2_plus && objects[o as usize].bytes <= 64 {
                        scan.read_mask[o as usize] |= byte_mask(offset, bytes);
                    }
                    vector::push(
                        &mut scan.accesses,
                        FrameAccess {
                            kind: FrameAccessKind::Read,
                            index: o,
                            offset,
                            bytes,
                        },
                    )?;
                }
                if writes {
                    if !o2_plus {
                        scan.extent[o as usize] = scan.extent[o as usize].max(bytes);
                    }
                    vector::push(
                        &mut scan.accesses,
                        FrameAccess {
                            kind: if !reads && offset == 0 {
                                FrameAccessKind::Write
                            } else {
                                FrameAccessKind::PartWrite
                            },
                            index: o,
                            offset,
                            bytes,
                        },
                    )?;
                }
            }
            if op == Op::CopyBytes
                && inst.flags & MF_COPY_DYNAMIC.0 == 0
                && inst.nops >= 2
                && frame_operand(&inst.ops[0])
                && frame_operand(&inst.ops[1])
                && inst.ops[0].reg == kFrame
                && inst.ops[0].index == kNoReg
                && inst.ops[1].reg == kFrame
                && inst.ops[1].index == kNoReg
            {
                let o_dst = index.find(inst.ops[0].disp);
                let o_src = index.find(inst.ops[1].disp);
                if o_dst != kNoId && o_src != kNoId && o_dst != o_src {
                    let dst_off = inst.ops[0].disp - objects[o_dst as usize].offset;
                    let src_off = inst.ops[1].disp - objects[o_src as usize].offset;
                    if dst_off != src_off {
                        vector::push(&mut scan.conflicts, (o_dst, o_src))?;
                    }
                }
            }
            if inst.eh != 0 {
                if inst.eh as usize > f.eh.landings.len()
                    || f.eh.landings[(inst.eh - 1) as usize].pad >= blocks
                {
                    return Ok(false);
                }
                vector::push(
                    &mut scan.accesses,
                    FrameAccess {
                        kind: FrameAccessKind::Landing,
                        index: f.eh.landings[(inst.eh - 1) as usize].pad,
                        offset: 0,
                        bytes: 0,
                    },
                )?;
            }
        }
    }
    scan.first[blocks as usize] = scan.accesses.len() as u32;
    scan.next_first[blocks as usize] = scan.next.len() as u32;
    Ok(true)
}
pub fn share_frame_objects(
    f: &mut Function,
    objects: &mut Vec<FrameObject>,
    o2_plus: bool,
) -> Result<u32, BadAlloc> {
    if objects.len() < 2 || f.stack_size == 0 || f.variadic || f.eh_records_pushed {
        return Ok(0);
    }
    let n = objects.len() as u32;
    let blocks = f.blocks.len() as u32;
    // Compaction occurs after all index reads.
    let index = FrameObjectIndex::new(objects)?;
    let mut scan = FrameScan::default();
    vector::assign(&mut scan.whole, n as usize, 1)?;
    vector::assign(&mut scan.extent, n as usize, 0)?;
    vector::assign(&mut scan.read_mask, n as usize, 0)?;
    vector::assign(&mut scan.first, blocks.wrapping_add(1) as usize, 0)?;
    vector::assign(&mut scan.next_first, blocks.wrapping_add(1) as usize, 0)?;
    if !if f.word_bytes == 4 {
        scan_frame::<4>(f, &index, &mut scan, o2_plus)
    } else {
        scan_frame::<8>(f, &index, &mut scan, o2_plus)
    }? {
        return Ok(0);
    }
    let accesses = &mut scan.accesses;
    let first = &mut scan.first;
    let mut number = Vec::new();
    vector::resize(&mut number, n as usize, kNoId)?;
    let mut members = Vec::new();
    for k in 0..n {
        if scan.whole[k as usize] != 0 {
            number[k as usize] = members.len() as u32;
            vector::push(&mut members, k)?;
        }
    }
    let count = members.len() as u32;
    let words = count.wrapping_add(63) / 64;
    if !(2..=kSharedObjects).contains(&count) || blocks as u64 * words as u64 > 1u64 << 20 {
        return Ok(0);
    }
    let mut kept = 0usize;
    let mut k = 0usize;
    for b in 0..blocks as usize {
        let end = first[b + 1] as usize;
        first[b] = kept as u32;
        while k < end {
            let mut a = accesses[k];
            k += 1;
            if a.kind != FrameAccessKind::Landing {
                if scan.whole[a.index as usize] == 0 {
                    continue;
                }
                if a.kind == FrameAccessKind::Write
                    && (a.offset != 0 || a.bytes < scan.extent[a.index as usize])
                {
                    a.kind = FrameAccessKind::PartWrite;
                }
                a.index = number[a.index as usize];
            }
            accesses[kept] = a;
            kept += 1;
        }
    }
    first[blocks as usize] = kept as u32;
    let mut live_in = Vec::new();
    vector::resize(&mut live_in, blocks as usize * words as usize, 0u64)?;
    let mut live = Vec::new();
    vector::resize(&mut live, words as usize, 0u64)?;
    let mut meets = Vec::new();
    vector::resize(&mut meets, count as usize * words as usize, 0u64)?;
    let mut killed = Vec::new();
    vector::resize(&mut killed, count as usize, 0u64)?;
    let mut dirty = Vec::new();
    let walk = |b: usize,
                meet: bool,
                live: &mut Vec<u64>,
                live_in: &Vec<u64>,
                meets: &mut Vec<u64>,
                killed: &mut Vec<u64>,
                dirty: &mut Vec<u32>|
     -> Result<(), BadAlloc> {
        live.fill(0);
        for &x in dirty.iter() {
            killed[x as usize] = 0;
        }
        dirty.clear();
        for k in scan.next_first[b]..scan.next_first[b + 1] {
            if scan.next[k as usize] < blocks {
                for w in 0..words as usize {
                    live[w] |= live_in[scan.next[k as usize] as usize * words as usize + w];
                }
            }
        }
        for k in (first[b]..first[b + 1]).rev() {
            let a = &accesses[k as usize];
            if a.kind == FrameAccessKind::Landing {
                let pad = a.index as usize * words as usize;
                for w in 0..words as usize {
                    live[w] |= live_in[pad + w];
                }
                for &x in dirty.iter() {
                    if (live_in[pad + (x / 64) as usize] >> (x % 64)) & 1 != 0 {
                        killed[x as usize] = 0;
                    }
                }
                continue;
            }
            let x = a.index;
            let orig = members[x as usize] as usize;
            let bit = 1u64 << (x % 64);
            if a.kind == FrameAccessKind::Read {
                live[(x / 64) as usize] |= bit;
                if killed[x as usize] != 0 && objects[orig].bytes <= 64 {
                    killed[x as usize] &= !byte_mask(a.offset, a.bytes);
                }
                continue;
            }
            if meet {
                for w in 0..words as usize {
                    meets[x as usize * words as usize + w] |= live[w];
                }
            }
            if a.kind == FrameAccessKind::Write {
                live[(x / 64) as usize] &= !bit;
                if o2_plus && objects[orig].bytes <= 64 {
                    if killed[x as usize] == 0 {
                        vector::push(dirty, x)?;
                    }
                    killed[x as usize] |= byte_mask(a.offset, a.bytes);
                }
            } else if o2_plus && objects[orig].bytes <= 64 {
                if killed[x as usize] == 0 {
                    vector::push(dirty, x)?;
                }
                killed[x as usize] |= byte_mask(a.offset, a.bytes);
                let need = scan.read_mask[orig];
                if (killed[x as usize] & need) == need {
                    live[(x / 64) as usize] &= !bit;
                }
            }
        }
        Ok(())
    };
    let mut sweeps = 0;
    let mut changed = true;
    while changed {
        if sweeps == kSharingSweeps {
            return Ok(0);
        }
        changed = false;
        for b in (0..blocks as usize).rev() {
            walk(
                b,
                false,
                &mut live,
                &live_in,
                &mut meets,
                &mut killed,
                &mut dirty,
            )?;
            let row = &mut live_in[b * words as usize..(b + 1) * words as usize];
            if live.as_slice() != row {
                row.copy_from_slice(&live);
                changed = true;
            }
        }
        sweeps += 1;
    }
    for b in 0..blocks as usize {
        walk(
            b,
            true,
            &mut live,
            &live_in,
            &mut meets,
            &mut killed,
            &mut dirty,
        )?;
    }
    complete_interference(&scan, &number, &mut meets, count, words);
    let mut into = Vec::new();
    vector::resize(&mut into, n as usize, kNoId)?;
    let shared = assign_frame_groups(f, objects, &index, &members, &number, &meets, &mut into)?;
    if shared == 0 {
        return Ok(0);
    }
    relocate_frame_objects(f, objects, &index, &into, o2_plus);
    compact_frame_objects(objects, &into);
    Ok(shared)
}

fn assign_frame_groups(
    f: &Function,
    objects: &[FrameObject],
    index: &FrameObjectIndex,
    members: &[u32],
    number: &[u32],
    meets: &[u64],
    into: &mut [u32],
) -> Result<u32, BadAlloc> {
    let count = members.len() as u32;
    let words = count.div_ceil(64);
    let mut order = Vec::new();
    vector::resize(&mut order, count as usize, 0u32)?;
    let mut leaders = Vec::new();
    for x in 0..count {
        order[x as usize] = x;
    }
    stable_sort::stable_sort(&mut order, |x, y| {
        objects[members[*x as usize] as usize].bytes > objects[members[*y as usize] as usize].bytes
    });
    let mut held = Vec::new();
    let mut shared = 0u32;
    // A value moved from one home to another is a load and a store, on an
    // edge into a phi mostly. Two such cells are given one place first when
    // nothing keeps them apart, and the move then moves nothing: placing by
    // size alone gives each of them to whichever cell came before.
    let mut group = Vec::new();
    vector::resize(&mut group, count as usize, kNoId)?;
    for looped in [true, false] {
        for block in &f.blocks {
            if block.r#loop != looped {
                continue;
            }
            for i in block.first..(block.first + block.count).saturating_sub(1) {
                let Some((from, to)) = home_copy(&f.insts[i as usize], &f.insts[i as usize + 1])
                else {
                    continue;
                };
                let a = index.find(from);
                let b = index.find(to);
                if a == kNoId
                    || b == kNoId
                    || a == b
                    || number[a as usize] == kNoId
                    || number[b as usize] == kNoId
                    || objects[a as usize].offset != from
                    || objects[b as usize].offset != to
                    || objects[a as usize].bytes != objects[b as usize].bytes
                    || objects[a as usize].align != objects[b as usize].align
                {
                    continue;
                }
                let xa = number[a as usize];
                let xb = number[b as usize];
                let free = |row: &[u64], x: u32| (row[(x / 64) as usize] >> (x % 64)) & 1 == 0;
                let (g, x) = match (group[xa as usize], group[xb as usize]) {
                    (kNoId, kNoId) => {
                        let row = &meets[xa as usize * words as usize..][..words as usize];
                        if !free(row, xb) {
                            continue;
                        }
                        group[xa as usize] = leaders.len() as u32;
                        vector::push(&mut leaders, a)?;
                        vector::insert_copy(&mut held, row)?;
                        (group[xa as usize], xb)
                    }
                    (g, kNoId) => (g, xb),
                    (kNoId, g) => (g, xa),
                    _ => continue,
                };
                let row = &mut held[g as usize * words as usize..][..words as usize];
                if !free(row, x) {
                    continue;
                }
                for w in 0..words as usize {
                    row[w] |= meets[x as usize * words as usize + w];
                }
                group[x as usize] = g;
                into[members[x as usize] as usize] = leaders[g as usize];
                shared += 1;
            }
        }
    }
    for x in order.iter().copied() {
        if group[x as usize] != kNoId {
            continue;
        }
        let object = &objects[members[x as usize] as usize];
        let mut g = 0usize;
        while g < leaders.len() {
            if (held[g * words as usize + (x / 64) as usize] >> (x % 64)) & 1u64 == 0
                && objects[leaders[g] as usize].align >= object.align
                && objects[leaders[g] as usize].bytes >= object.bytes
            {
                break;
            }
            g += 1;
        }
        if g == leaders.len() {
            vector::push(&mut leaders, members[x as usize])?;
            vector::insert_copy(
                &mut held,
                &meets[x as usize * words as usize..(x as usize + 1) * words as usize],
            )?;
            continue;
        }
        for w in 0..words as usize {
            held[g * words as usize + w] |= meets[x as usize * words as usize + w];
        }
        into[members[x as usize] as usize] = leaders[g];
        shared += 1;
    }
    Ok(shared)
}

// A whole register read from one frame cell and written to another by the
// next instruction: the two displacements.
fn home_copy(load: &Inst, store: &Inst) -> Option<(i32, i32)> {
    let cell = |op: &Operand| {
        op.kind == OperandKind::Mem
            && op.symbol == kNoId
            && op.reg == kFrame
            && op.index == kNoReg
            && op.disp <= 0
    };
    let moved = matches!(
        (load.opcode(), store.opcode()),
        (Op::Load, Op::Store) | (Op::FMov, Op::FMov)
    );
    (moved
        && load.nops == 2
        && store.nops == 2
        && load.r#type == store.r#type
        && (load.flags | store.flags) & MF_VOLATILE.0 == 0
        && load.ops[0].kind == OperandKind::Reg
        && store.ops[1].kind == OperandKind::Reg
        && load.ops[0].reg == store.ops[1].reg
        && cell(&load.ops[1])
        && cell(&store.ops[0]))
    .then_some((load.ops[1].disp, store.ops[0].disp))
}
fn compact_frame_objects(objects: &mut Vec<FrameObject>, into: &[u32]) {
    let n = objects.len();
    let mut left = 0usize;
    for k in 0..n {
        if into[k] == kNoId {
            objects[left] = objects[k];
            left += 1;
        }
    }
    objects.truncate(left);
}
fn complete_interference(
    scan: &FrameScan,
    number: &[u32],
    meets: &mut [u64],
    count: u32,
    words: u32,
) {
    for &(o_dst, o_src) in &scan.conflicts {
        let x_dst = number[o_dst as usize];
        let x_src = number[o_src as usize];
        if x_dst != kNoId && x_src != kNoId && x_dst != x_src {
            meets[x_dst as usize * words as usize + (x_src / 64) as usize] |= 1u64 << (x_src % 64);
            meets[x_src as usize * words as usize + (x_dst / 64) as usize] |= 1u64 << (x_dst % 64);
        }
    }
    for x in 0..count {
        for w in 0..words {
            let mut rest = meets[x as usize * words as usize + w as usize];
            while rest != 0 {
                let y = 64 * w + rest.trailing_zeros();
                meets[y as usize * words as usize + (x / 64) as usize] |= 1u64 << (x % 64);
                rest &= rest - 1;
            }
        }
    }
}
fn relocate_frame_objects(
    f: &mut Function,
    objects: &[FrameObject],
    index: &FrameObjectIndex,
    into: &[u32],
    o2_plus: bool,
) {
    let relocate = |disp: &mut i32| {
        let o = index.find(*disp);
        if o != kNoId && into[o as usize] != kNoId {
            *disp = disp.wrapping_add(
                objects[into[o as usize] as usize]
                    .offset
                    .wrapping_sub(objects[o as usize].offset),
            );
        }
    };
    for inst in &mut f.insts {
        let mut k = 0usize;
        while k < inst.nops as usize && inst.opcode() != Op::Nop {
            if frame_operand(&inst.ops[k]) {
                relocate(&mut inst.ops[k].disp);
            }
            k += 1;
        }
        if o2_plus
            && inst.opcode() == Op::CopyBytes
            && inst.flags & (MF_COPY_DYNAMIC.0 | MF_VOLATILE.0) == 0
            && inst.nops >= 2
            && frame_operand(&inst.ops[0])
            && frame_operand(&inst.ops[1])
            && inst.ops[0].reg == kFrame
            && inst.ops[1].reg == kFrame
            && inst.ops[0].index == kNoReg
            && inst.ops[1].index == kNoReg
            && inst.ops[0].disp == inst.ops[1].disp
        {
            inst.op = Op::Nop;
            inst.nops = 0;
            inst.ops[0] = Operand::default();
            inst.ops[1] = Operand::default();
        }
    }
    for binding in &mut f.bindings {
        if binding.offset < 0 {
            relocate(&mut binding.offset);
        }
    }
    // A cell read and written back at once keeps what it holds, and the
    // read goes too when the next thing done with its register is to load
    // it again.
    for block in &f.blocks {
        let end = (block.first + block.count) as usize;
        for i in block.first as usize..end.saturating_sub(1) {
            if !home_copy(&f.insts[i], &f.insts[i + 1]).is_some_and(|(from, to)| from == to) {
                continue;
            }
            let reg = f.insts[i].ops[0].reg;
            let reloaded = reloaded_before_use(&f.insts[i + 2..end], reg);
            for at in if reloaded { i..i + 2 } else { i + 1..i + 2 } {
                let inst = &mut f.insts[at];
                inst.op = Op::Nop;
                inst.nops = 0;
                inst.ops[0] = Operand::default();
                inst.ops[1] = Operand::default();
            }
        }
    }
}
// Whether the plain moves that follow load `reg` whole before anything reads
// it. Anything but a plain move ends the search without an answer.
fn reloaded_before_use(rest: &[Inst], reg: Reg) -> bool {
    let names = |op: &Operand| match op.kind {
        OperandKind::Reg => op.reg == reg,
        OperandKind::Mem => op.reg == reg || op.index == reg,
        _ => false,
    };
    for inst in rest {
        match inst.opcode() {
            Op::Nop => {}
            Op::Load | Op::Store | Op::FMov if inst.nops == 2 => {
                if names(&inst.ops[1])
                    || (inst.ops[0].kind == OperandKind::Mem && names(&inst.ops[0]))
                {
                    return false;
                }
                if names(&inst.ops[0]) {
                    return matches!(
                        inst.r#type,
                        TypeKind::I32
                            | TypeKind::U32
                            | TypeKind::I64
                            | TypeKind::Ptr
                            | TypeKind::F64
                            | TypeKind::V128
                    ) && inst.opcode() != Op::Store;
                }
            }
            _ => return false,
        }
    }
    false
}

fn order_frame_at_width<const WORD_BYTES: u32>(
    f: &mut Function,
    objects: &Vec<FrameObject>,
    fewer: bool,
) -> Result<bool, BadAlloc> {
    if objects.len() < if fewer { 1 } else { 2 }
        || f.stack_size == 0
        || f.variadic
        || f.eh_records_pushed
    {
        return Ok(false);
    }
    let n = objects.len() as u32 as usize;
    let mut order = crate::compat::cpp_try!(ByteRangeOrder::with_slots(objects, n));
    let mut rank = Vec::new();
    vector::resize(&mut rank, n, 0u32)?;
    order.order_by_offset();
    let by_offset = order.indices();
    for r in 0..n {
        rank[by_offset[r] as usize] = r as u32;
    }
    let find = |disp| find_frame_object(&order, disp);
    let mut frequency = Vec::new();
    if f.code_labels.is_empty() {
        block_frequencies_scoped(f, &mut frequency, None, None)?;
    }
    let mut weight = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut weight, n, 0u64));
    let end_of = |o: usize| objects[o].offset as i64 + objects[o].bytes as i64;
    let mut glued = Vec::new();
    vector::resize(&mut glued, n, 0u8)?;
    for b in 0..f.blocks.len() as u32 {
        let block = &f.blocks[b as usize];
        let w = if frequency.is_empty() {
            1
        } else {
            frequency[b as usize]
        };
        for i in block.first..block.first.wrapping_add(block.count) {
            let inst = &f.insts[i as usize];
            let op = inst.opcode();
            if op == Op::VaStart || op == Op::EhPush {
                return Ok(false);
            }
            for k in 0..inst.nops as usize {
                let operand = &inst.ops[k];
                if !frame_operand(operand) {
                    continue;
                }
                let o = find(operand.disp);
                if o == kNoId {
                    return Ok(false);
                }
                let mut r = rank[o as usize] as usize;
                while operand.index == kNoReg
                    && operand.disp as i64 + access_bytes::<WORD_BYTES>(inst) as i64
                        > end_of(by_offset[r] as usize)
                {
                    if r + 1 == n
                        || objects[by_offset[r + 1] as usize].offset as i64
                            != end_of(by_offset[r] as usize)
                    {
                        return Ok(false);
                    }
                    glued[r] = 1;
                    r += 1;
                }
                weight[o as usize] = weight[o as usize].wrapping_add(w);
            }
        }
    }
    #[derive(Clone, Copy)]
    struct Unit {
        low: u32,
        high: u32,
        first: u32,
        bytes: u32,
        align: u32,
        weight: u64,
    }
    let mut units = Vec::new();
    for r in 0..n {
        if r == 0 || glued[r - 1] == 0 {
            vector::push(
                &mut units,
                Unit {
                    low: r as u32,
                    high: r as u32,
                    first: by_offset[r],
                    bytes: 0,
                    align: 1,
                    weight: 0,
                },
            )?;
        }
        let unit = units.last_mut().unwrap();
        unit.high = r as u32;
        unit.first = unit.first.min(by_offset[r]);
        unit.bytes = (end_of(by_offset[r] as usize)
            - objects[by_offset[unit.low as usize] as usize].offset as i64)
            as u32;
        unit.align = unit.align.max(objects[by_offset[r] as usize].align.max(1));
        unit.weight = unit.weight.wrapping_add(weight[by_offset[r] as usize]);
    }
    sort::sort(&mut units, |x, y| x.first < y.first);
    let bottom = f.omit_frame_pointer;
    stable_sort::stable_sort(&mut units, |x, y| {
        let dx = x.weight as u128 * y.bytes as u128;
        let dy = y.weight as u128 * x.bytes as u128;
        if bottom { dx < dy } else { dx > dy }
    });
    let mut moved = Vec::new();
    vector::resize(&mut moved, n, 0i32)?;
    let mut size = 0u32;
    let mut changed = false;
    for unit in &units {
        let base = objects[by_offset[unit.low as usize] as usize].offset;
        let phase = (-(base as i64)) as u32 & unit.align.wrapping_sub(1);
        size = size.wrapping_add(unit.bytes);
        size = size.wrapping_add(phase.wrapping_sub(size) & unit.align.wrapping_sub(1));
        for offset_entry in by_offset[..unit.high as usize + 1]
            .iter()
            .skip(unit.low as usize)
        {
            let k = *offset_entry as usize;
            moved[k] = objects[k]
                .offset
                .wrapping_sub(base)
                .wrapping_sub(size as i32);
            changed = changed || moved[k] != objects[k].offset;
        }
    }
    let saved = f.preserve_mask.count_ones();
    if saved != 0 {
        size = align_up(size.wrapping_add(WORD_BYTES.wrapping_mul(saved)), 16);
    }
    if !changed && align_up(size, 16) == f.stack_size {
        return Ok(false);
    }
    let relocate = |disp: &mut i32| {
        let o = find(*disp);
        if o != kNoId {
            *disp += moved[o as usize] - objects[o as usize].offset;
        }
    };
    for inst in &mut f.insts {
        for k in 0..inst.nops as usize {
            if frame_operand(&inst.ops[k]) {
                relocate(&mut inst.ops[k].disp);
            }
        }
    }
    for binding in &mut f.bindings {
        if binding.offset < 0 {
            relocate(&mut binding.offset);
        }
    }
    for binding in &mut f.debug_slots {
        if binding.offset < 0 {
            relocate(&mut binding.offset);
        }
    }
    if f.scratch_bytes != 0 {
        relocate(&mut f.scratch_offset);
    }
    if f.eh.slot < 0 {
        relocate(&mut f.eh.slot);
    }
    if saved != 0 {
        f.preserve_offset = (size as i32).wrapping_neg();
    }
    f.stack_size = align_up(size, 16);
    Ok(true)
}

pub fn order_frame(
    f: &mut Function,
    objects: &Vec<FrameObject>,
    fewer: bool,
) -> Result<bool, BadAlloc> {
    if f.word_bytes == 4 {
        order_frame_at_width::<4>(f, objects, fewer)
    } else {
        order_frame_at_width::<8>(f, objects, fewer)
    }
}
