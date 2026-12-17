use super::function_ir_h::*;
use super::loops_cpp::{find_loops, index_upper_bound};
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::passes_h::{HeldBody, HeldFunction};
use crate::compat::indexed::{DenseSlice, DenseSliceMut, IndexSpace, OptIdx};
use crate::compat::{BadAlloc, sort, vector};
use std::cell::Cell;
use std::convert::Infallible;
use std::mem;

// Field lists grow on demand. The per-eightbyte masks below cover 512 bytes.
const kMaxFields: u32 = 64;
// Keep the old expansion limit for copies with no scalar field accesses.
// Splitting those into filler words can prevent whole-copy forwarding.
const kMaxCopyFields: u32 = 16;
#[repr(C)]
#[derive(Clone, Copy)]
struct SlotAddress {
    slot: SlotId,
    offset: i64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Field {
    offset: u64,
    r#type: Type,
    packed: bool,
}
#[derive(Clone, Copy)]
struct AccessRange {
    first: u64,
    end: u64,
    indexed: bool,
}
#[repr(C)]
struct SlotFacts {
    // A Cell: escape clears it through a shared borrow of the pass while an
    // operand walk borrows the body.
    candidate: Cell<bool>,
    partial: bool,
    call_written: bool,
    copied_out: bool,
    parameter_copy: bool,
    zeroed: bool,
    fills: u32,
    read_apart: bool,
    // Rust drops fields in declaration order, so list the owning fields
    // in the order their C++ destructors run.
    wholes: Vec<(u64, bool)>,
    writes: Vec<(u64, u64)>,
    reads: Vec<(u64, u64)>,
    stores: Vec<(u64, u64)>,
    spans: Vec<(u64, u64)>,
    indexed: Vec<(u64, u64)>,
    recurrent: Vec<u64>,
    fields: Vec<Field>,
    direct: Vec<Field>,
    packed: u64,
    whole: u64,
    loose: u64,
    forced: u64,
}
impl Default for SlotFacts {
    fn default() -> Self {
        Self {
            candidate: Cell::new(true),
            partial: false,
            call_written: false,
            copied_out: false,
            parameter_copy: false,
            zeroed: false,
            fills: 0,
            read_apart: false,
            direct: Vec::new(),
            fields: Vec::new(),
            recurrent: Vec::new(),
            indexed: Vec::new(),
            spans: Vec::new(),
            stores: Vec::new(),
            reads: Vec::new(),
            writes: Vec::new(),
            wholes: Vec::new(),
            packed: 0,
            whole: 0,
            loose: 0,
            forced: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct SlotCopy {
    from: SlotAddress,
    to: SlotAddress,
    bytes: u64,
}
fn filler_type(bytes: u64) -> Type {
    Type::scalar(if bytes == 1 {
        TypeKind::U8
    } else if bytes == 2 {
        TypeKind::U16
    } else if bytes == 4 {
        TypeKind::U32
    } else {
        TypeKind::I64
    })
}
fn scalar_zero(inst: &Instruction) -> bool {
    inst.op == Opcode::ZeroInit
        && inst.flags & IF_VOLATILE.0 == 0
        && matches!(inst.immediate, 1 | 2 | 4 | 8)
}
// An i64 at byte four straddles two packed words. Only allow this
// when both whole words fit in the object and its packing mask.
fn split_word(f: Field, size: u64) -> bool {
    f.r#type.kind() == TypeKind::I64
        && f.offset % 8 == 4
        && f.offset / 8 < 63
        && f.offset + 12 <= size
}
// An 8-byte aligned i128 spans two adjacent eightbyte chunks.
fn split_wide(f: Field, size: u64) -> bool {
    f.r#type.kind() == TypeKind::I128
        && f.offset.is_multiple_of(8)
        && f.offset / 8 < 63
        && f.offset + 16 <= size
}

// A six-byte record, for example, can use a four-byte field and a
// two-byte field. Keep the ordinary eightbyte masks for full chunks.
// Never split a scalar or widen a copy beyond the bytes it covers.
fn pack_short_tail(facts: &mut SlotFacts, size: u64) -> Result<(), BadAlloc> {
    let tail = size % 8;
    if !matches!(tail, 1 | 3 | 5 | 6 | 7) || facts.partial || !facts.indexed.is_empty() {
        return Ok(());
    }
    // A one-byte tail only needs packing if distinct scalar views overlap.
    // Fields are sorted and deduplicated before selecting the storage type.
    if tail == 1
        && (facts.fields.len() < 2 || facts.fields[facts.fields.len() - 2].offset != size - 1)
    {
        return Ok(());
    }
    let mut pack = 0;
    for bytes in [4u64, 2, 1] {
        if tail & bytes == 0 {
            continue;
        }
        let end = size & !(bytes - 1);
        let start = end - bytes;
        let mut seen = start;
        let mut overlap = false;
        for f in &facts.fields {
            let upper = f.offset.saturating_add(storage_bytes(f.r#type));
            if f.offset >= end || upper <= start {
                continue;
            }
            if f.offset < start || upper > end || !f.r#type.is_integer() {
                return Ok(());
            }
            overlap |= f.offset < seen;
            seen = upper;
        }
        let mut copied = false;
        for &(left, right) in &facts.spans {
            if left < end && right > start {
                if left > start || right < end {
                    return Ok(());
                }
                copied = true;
            }
        }
        if overlap || (copied && seen > start) {
            pack |= bytes;
        }
    }
    if pack != 0 {
        for bytes in [4u64, 2, 1] {
            if pack & bytes == 0 {
                continue;
            }
            let end = size & !(bytes - 1);
            let start = end - bytes;
            facts.fields.retain(|f| f.offset < start || f.offset >= end);
            vector::push(
                &mut facts.fields,
                Field {
                    offset: start,
                    r#type: filler_type(bytes),
                    packed: true,
                },
            )?;
        }
        sort::sort(&mut facts.fields, |x, y| x.offset < y.offset);
    }
    Ok(())
}

fn widen_integer_fields(facts: &mut SlotFacts, size: u64) -> Result<bool, BadAlloc> {
    pack_short_tail(facts, size)?;
    let mut needed = 0u64;
    for i in 0..facts.fields.len() {
        let f = facts.fields[i];
        let end = f.offset.wrapping_add(storage_bytes(f.r#type));
        if (split_word(f, size) || split_wide(f, size))
            && !facts.partial
            && facts.indexed.is_empty()
            && (!facts.spans.is_empty() || facts.forced != 0)
        {
            needed |= 3u64 << (f.offset / 8);
        }
        let mut j = i + 1;
        while j < facts.fields.len() && facts.fields[j].offset < end {
            let g = facts.fields[j];
            if f.offset < g.offset.wrapping_add(storage_bytes(g.r#type))
                && !(f.offset == g.offset
                    && (f.r#type == g.r#type
                        || float_twins(f.r#type, g.r#type)
                        || integer_twins(f.r#type, g.r#type)))
            {
                if f.offset / 8 >= 64 || g.offset / 8 >= 64 {
                    return Ok(false);
                }
                needed |= if split_word(f, size) || split_wide(f, size) {
                    3u64 << (f.offset / 8)
                } else {
                    1u64 << (f.offset / 8)
                };
                needed |= if split_word(g, size) || split_wide(g, size) {
                    3u64 << (g.offset / 8)
                } else {
                    1u64 << (g.offset / 8)
                };
            }
            j += 1;
        }
    }
    if needed == 0 {
        return Ok(true);
    }
    for chunk in 0..64 {
        if (needed >> chunk) & 1 == 0 {
            continue;
        }
        let start = chunk as u64 * 8;
        let end = start.wrapping_add(8).min(size);
        let width = end.wrapping_sub(start);
        if start >= size || (width != 2 && width != 4 && width != 8) {
            return Ok(false);
        }
        for f in &facts.fields {
            if f.offset < end
                && f.offset.wrapping_add(storage_bytes(f.r#type)) > start
                && !((split_word(*f, size) || split_wide(*f, size))
                    && (needed >> (f.offset / 8)) & 3 == 3)
                && (!(f.r#type.is_integer()
                    || f.r#type.is_pointer()
                    || f.r#type.kind() == TypeKind::F32
                    || f.r#type.kind() == TypeKind::F64)
                    || f.offset < start
                    || f.offset.wrapping_add(storage_bytes(f.r#type)) > end)
            {
                return Ok(false);
            }
        }
        for span in &facts.spans {
            if span.0 < end && span.1 > start && !(span.0 <= start && span.1 >= end) {
                return Ok(false);
            }
        }
    }
    let mut fields = Vec::new();
    for f in &facts.fields {
        if f.offset / 8 >= 64 || (needed >> (f.offset / 8)) & 1 == 0 {
            crate::compat::cpp_try!(vector::push(&mut fields, *f));
        }
    }
    for chunk in 0..64 {
        if (needed >> chunk) & 1 != 0 {
            let start = chunk as u64 * 8;
            crate::compat::cpp_try!(vector::push(
                &mut fields,
                Field {
                    offset: start,
                    r#type: filler_type(8.min(size.wrapping_sub(start))),
                    packed: true
                }
            ));
        }
    }
    mem::swap(&mut facts.fields, &mut fields);
    facts.forced |= needed;
    Ok(true)
}
fn distinct(fields: &mut Vec<Field>) {
    sort::sort(fields, |x, y| {
        x.offset < y.offset || (x.offset == y.offset && x.r#type.kind() < y.r#type.kind())
    });
    fields.dedup_by(|x, y| x.offset == y.offset && x.r#type == y.r#type);
}
fn canonicalize_object_values(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let mut alias = Vec::new();
    let mut changed = false;
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| -> Result<bool, BadAlloc> {
            let layout_d = blks.validate_slice(&body.layout);
            let temps_d = tmps.slice(&body.temps);
            let mut blocks_d = blks.slice_mut(&mut body.blocks);
            let mut insts_d = insts.slice_mut(&mut body.instructions);
            for &block in layout_d {
                let mut i = blocks_d[block].first;
                while let Some(iid) = insts.next_link(i) {
                    let inst = &mut insts_d[iid];
                    if inst.op == Opcode::Copy && inst.r#type.is_object() {
                        let from = inst.ops[0];
                        if from.is(ValueKind::Temp)
                            && temps_d[tmps.expect(from.index)].r#type == inst.r#type
                        {
                            if alias.is_empty() {
                                crate::compat::cpp_try!(vector::assign(
                                    &mut alias,
                                    tmps.len(),
                                    Value::none()
                                ));
                            }
                            alias[tmps.expect(inst.result).usize()] = from;
                        } else {
                            inst.op = Opcode::Load;
                        }
                        changed = true;
                    }
                    i = inst.next;
                }
            }
            if alias.is_empty() {
                return Ok(changed);
            }
            let mut alias_d = tmps.slice_mut(&mut alias);
            #[inline(always)]
            fn resolve<'t>(
                tmps: IndexSpace<'t>,
                alias_d: &mut DenseSliceMut<'t, '_, Value>,
                mut value: Value,
            ) -> Value {
                let mut root = value;
                while root.is(ValueKind::Temp) {
                    let next = alias_d[tmps.expect(root.index)];
                    if next.is(ValueKind::None) {
                        break;
                    }
                    root = next;
                }
                while value.is(ValueKind::Temp) {
                    let vid = tmps.expect(value.index);
                    let next = alias_d[vid];
                    if next.is(ValueKind::None) {
                        break;
                    }
                    alias_d[vid] = root;
                    value = next;
                }
                root
            }
            let operands = &mut body.operands;
            for &block in layout_d {
                let mut prev = OptIdx::NONE;
                let mut i = blocks_d[block].first;
                while let Some(iid) = insts.next_link(i) {
                    let (next, unlink) = {
                        let inst = &mut insts_d[iid];
                        let next = inst.next;
                        let Ok(()) = for_each_operand_mut(operands, inst, |value: &mut Value| {
                            *value = resolve(tmps, &mut alias_d, *value);
                            Ok::<(), Infallible>(())
                        });
                        let unlink = tmps
                            .next_link(inst.result)
                            .is_some_and(|r| !alias_d[r].is(ValueKind::None));
                        (next, unlink)
                    };
                    if unlink {
                        unlink_after_dense(&mut blocks_d, &mut insts_d, block, prev, iid);
                    } else {
                        prev = iid.opt();
                    }
                    i = next;
                }
            }
            Ok(true)
        },
    )
}

struct AggregateSlots<'a, 'ctx> {
    function: HeldFunction<'a, 'ctx>,
    // Rust drops fields in declaration order, so list the owning fields
    // in the order their C++ destructors run.
    first_field: Vec<u32>,
    analysis: SlotAnalysis,
}
// Analysis owns only its original scratch columns. It can borrow the
// instruction, slot and program tables without keeping a raw body identity.
struct SlotAnalysis {
    copies: Vec<SlotCopy>,
    filled: Vec<SlotId>,
    facts: Vec<SlotFacts>,
    extent: Vec<u64>,
    address: Vec<SlotAddress>,
    partial_copy: bool,
}

fn extent_of(extent: &[u64], v: Value) -> u64 {
    if extent.is_empty() || !v.is(ValueKind::Temp) {
        0
    } else {
        extent[v.index as usize]
    }
}
fn address_of<'t>(
    tmps: IndexSpace<'t>,
    address: DenseSlice<'t, '_, SlotAddress>,
    v: Value,
) -> Option<SlotAddress> {
    if v.is(ValueKind::Slot) {
        Some(SlotAddress {
            slot: v.index,
            offset: 0,
        })
    } else if v.is(ValueKind::Temp) {
        let addr = address[tmps.expect(v.index)];
        (addr.slot != kNoId).then_some(addr)
    } else {
        None
    }
}
fn escape<'t, 's>(
    tmps: IndexSpace<'t>,
    slots: IndexSpace<'s>,
    address: DenseSlice<'t, '_, SlotAddress>,
    facts: DenseSlice<'s, '_, SlotFacts>,
    v: Value,
) {
    if v.is(ValueKind::Slot) {
        facts[slots.expect(v.index)].candidate.set(false);
    } else if v.is(ValueKind::Temp) {
        let addr = address[tmps.expect(v.index)];
        if addr.slot != kNoId {
            facts[slots.expect(addr.slot)].candidate.set(false);
        }
    }
}
#[inline(never)]
fn record_access(
    facts: &mut SlotFacts,
    slot_type: Type,
    offset: i64,
    extent: u64,
    r#type: Type,
    flags: u8,
) -> Result<(), BadAlloc> {
    if r#type.is_object() || offset < 0 {
        facts.candidate.set(false);
        return Ok(());
    }
    if extent != 0 {
        let end = (offset as u64)
            .wrapping_add(extent)
            .wrapping_add(storage_bytes(r#type));
        if end > storage_bytes(slot_type) {
            facts.candidate.set(false);
        } else {
            crate::compat::cpp_try!(vector::push(&mut facts.indexed, (offset as u64, end)));
        }
        return Ok(());
    }
    let store = flags & 1 != 0;
    let zero = flags & 2 != 0;
    crate::compat::cpp_try!(vector::push(
        &mut facts.fields,
        Field {
            offset: offset as u64,
            r#type,
            packed: false,
        },
    ));
    facts.zeroed = facts.zeroed || zero;
    if r#type.kind() == TypeKind::I64 && offset % 8 == 0 {
        crate::compat::cpp_try!(vector::push(&mut facts.wholes, (offset as u64, !store),));
    }
    if store {
        let span = (
            offset as u64,
            (offset as u64).wrapping_add(storage_bytes(r#type)),
        );
        crate::compat::cpp_try!(vector::push(&mut facts.stores, span));
        crate::compat::cpp_try!(vector::push(&mut facts.writes, span));
    }
    Ok(())
}
#[inline(never)]
fn record_span(
    facts: &mut SlotFacts,
    offset: i64,
    extent: u64,
    bytes: u64,
    read: bool,
) -> Result<(), BadAlloc> {
    if offset < 0 || extent != 0 {
        facts.candidate.set(false);
        return Ok(());
    }
    let s = (offset as u64, (offset as u64).wrapping_add(bytes));
    crate::compat::cpp_try!(vector::push(&mut facts.spans, s));
    crate::compat::cpp_try!(vector::push(
        if read {
            &mut facts.reads
        } else {
            &mut facts.writes
        },
        s,
    ));
    Ok(())
}
#[inline(never)]
fn record_fill(
    facts: &mut SlotFacts,
    filled: &mut Vec<SlotId>,
    slot: SlotId,
    offset: i64,
    slot_type: Type,
    bytes: u64,
) -> Result<(), BadAlloc> {
    if offset != 0 || bytes != storage_bytes(slot_type) {
        return Ok(());
    }
    facts.fills = facts.fills.wrapping_add(1);
    vector::push(filled, slot)
}

impl SlotAnalysis {
    fn new() -> Self {
        Self {
            address: Vec::new(),
            extent: Vec::new(),
            facts: Vec::new(),
            filled: Vec::new(),
            copies: Vec::new(),
            partial_copy: false,
        }
    }
    fn address_extent(&self, v: Value) -> u64 {
        if !v.is(ValueKind::Temp) || self.extent.is_empty() {
            0
        } else {
            self.extent[v.index as usize]
        }
    }
    fn address_of(&self, v: Value, out: &mut SlotAddress) -> bool {
        if v.is(ValueKind::Slot) {
            *out = SlotAddress {
                slot: v.index,
                offset: 0,
            };
            return true;
        }
        if v.is(ValueKind::Temp)
            && let Some(&addr) = self.address.get(v.index as usize)
            && addr.slot != kNoId
        {
            *out = addr;
            return true;
        }
        false
    }
    fn analyze(&mut self, context: &FunctionContext<'_>, b: &FunctionBody) -> Result<(), BadAlloc> {
        self.reset_slot_analysis(b)?;
        IndexSpace::with5(
            b.blocks.len(),
            b.instructions.len(),
            b.temps.len(),
            b.slots.len(),
            b.literals.len(),
            |blks, insts, tmps, slots, lits| -> Result<(), BadAlloc> {
                let blocks_d = blks.slice(&b.blocks);
                let insts_d = insts.slice(&b.instructions);
                let temps_d = tmps.slice(&b.temps);
                let slots_d = slots.slice(&b.slots);
                let lits_d = lits.slice(&b.literals);
                let layout_d = blks.validate_slice(&b.layout);
                let mut address_d = tmps.slice_mut(&mut self.address);
                let mut facts_d = slots.slice_mut(&mut self.facts);
                for &block in layout_d {
                    self.filled.clear();
                    let mut i = blocks_d[block].first;
                    while let Some(iid) = insts.next_link(i) {
                        let inst = &insts_d[iid];
                        macro_rules! next_instruction {
                            () => {{
                                i = inst.next;
                                continue;
                            }};
                        }
                        match inst.op {
                            Opcode::Addr => {
                                if inst.ops[0].is(ValueKind::Slot) {
                                    address_d[tmps.expect(inst.result)] = SlotAddress {
                                        slot: inst.ops[0].index,
                                        offset: 0,
                                    };
                                }
                                next_instruction!();
                            }
                            Opcode::Copy => {
                                if inst.r#type.is_pointer()
                                    && let Some(a) =
                                        address_of(tmps, address_d.as_ref(), inst.ops[0])
                                {
                                    let res = tmps.expect(inst.result);
                                    address_d[res] = a;
                                    if !self.extent.is_empty() {
                                        self.extent[res.usize()] =
                                            extent_of(&self.extent, inst.ops[0]);
                                    }
                                    next_instruction!();
                                }
                            }
                            Opcode::Index => {
                                if let Some(mut a) =
                                    address_of(tmps, address_d.as_ref(), inst.ops[0])
                                {
                                    let element = storage_bytes(inst.r#type);
                                    let mut extent = extent_of(&self.extent, inst.ops[0]);
                                    let sid = slots.expect(a.slot);
                                    let valid = if inst.ops[1].is(ValueKind::Integer) {
                                        let bits = lits_d[lits.expect(inst.ops[1].index)];
                                        let offset = a.offset as i128
                                            + (bits.low as i64 as i128) * element as i128;
                                        if offset < 0
                                            || offset > storage_bytes(slots_d[sid].r#type) as i128
                                        {
                                            false
                                        } else {
                                            a.offset = offset as i64;
                                            true
                                        }
                                    } else {
                                        let bound = index_upper_bound(b, inst.ops[1]);
                                        if bound >= (1u64 << 32) || element >= (1u64 << 16) {
                                            false
                                        } else {
                                            extent =
                                                extent.wrapping_add(bound.wrapping_mul(element));
                                            a.offset >= 0
                                                && (a.offset as u64).wrapping_add(extent)
                                                    <= storage_bytes(slots_d[sid].r#type)
                                        }
                                    };
                                    if valid {
                                        let res = tmps.expect(inst.result);
                                        address_d[res] = a;
                                        if extent != 0 {
                                            if self.extent.is_empty() {
                                                crate::compat::cpp_try!(vector::assign(
                                                    &mut self.extent,
                                                    tmps.len(),
                                                    0
                                                ));
                                            }
                                            self.extent[res.usize()] = extent;
                                        }
                                        next_instruction!();
                                    }
                                }
                            }
                            Opcode::Load => {
                                if inst.flags & IF_VOLATILE.0 == 0 {
                                    if let Some(a) =
                                        address_of(tmps, address_d.as_ref(), inst.ops[0])
                                    {
                                        let sid = slots.expect(a.slot);
                                        if !self.filled.contains(&a.slot) {
                                            facts_d[sid].read_apart = true;
                                        }
                                        let ext = extent_of(&self.extent, inst.ops[0]);
                                        crate::compat::cpp_try!(record_access(
                                            &mut facts_d[sid],
                                            slots_d[sid].r#type,
                                            a.offset,
                                            ext,
                                            inst.r#type,
                                            0
                                        ));
                                    }
                                    next_instruction!();
                                }
                            }
                            Opcode::Store => {
                                let dest_addr = address_of(tmps, address_d.as_ref(), inst.ops[1]);
                                if dest_addr.is_none() {
                                    self.filled.clear();
                                }
                                if inst.flags & IF_VOLATILE.0 == 0 {
                                    escape(
                                        tmps,
                                        slots,
                                        address_d.as_ref(),
                                        facts_d.as_ref(),
                                        inst.ops[0],
                                    );
                                    if let Some(a) = dest_addr {
                                        let sid = slots.expect(a.slot);
                                        let ext = extent_of(&self.extent, inst.ops[1]);
                                        crate::compat::cpp_try!(record_access(
                                            &mut facts_d[sid],
                                            slots_d[sid].r#type,
                                            a.offset,
                                            ext,
                                            inst.r#type,
                                            1
                                        ));
                                    }
                                    next_instruction!();
                                }
                            }
                            Opcode::CopyObject => {
                                let to_addr = address_of(tmps, address_d.as_ref(), inst.ops[1]);
                                if to_addr.is_none() {
                                    self.filled.clear();
                                }
                                if inst.ops[0].is(ValueKind::Temp)
                                    && temps_d[tmps.expect(inst.ops[0].index)].r#type.is_object()
                                {
                                    if inst.ops[0].index < b.parameter_count {
                                        if let Some(to) = to_addr {
                                            facts_d[slots.expect(to.slot)].candidate.set(false);
                                        }
                                    } else if let Some(to) = to_addr {
                                        let sid = slots.expect(to.slot);
                                        let ext = extent_of(&self.extent, inst.ops[1]);
                                        crate::compat::cpp_try!(record_span(
                                            &mut facts_d[sid],
                                            to.offset,
                                            ext,
                                            inst.immediate as u64,
                                            false
                                        ));
                                        crate::compat::cpp_try!(record_fill(
                                            &mut facts_d[sid],
                                            &mut self.filled,
                                            to.slot,
                                            to.offset,
                                            slots_d[sid].r#type,
                                            inst.immediate as u64
                                        ));
                                    }
                                    next_instruction!();
                                }
                                let from_addr = address_of(tmps, address_d.as_ref(), inst.ops[0]);
                                if let Some(from) = from_addr {
                                    let sid = slots.expect(from.slot);
                                    let ext = extent_of(&self.extent, inst.ops[0]);
                                    crate::compat::cpp_try!(record_span(
                                        &mut facts_d[sid],
                                        from.offset,
                                        ext,
                                        inst.immediate as u64,
                                        true
                                    ));
                                }
                                if let Some(to) = to_addr {
                                    let sid = slots.expect(to.slot);
                                    if inst.ops[0].is(ValueKind::Temp)
                                        && inst.ops[0].index < b.parameter_count
                                        && inst.flags & IF_VOLATILE.0 == 0
                                    {
                                        facts_d[sid].parameter_copy = true;
                                    }
                                    let ext = extent_of(&self.extent, inst.ops[1]);
                                    crate::compat::cpp_try!(record_span(
                                        &mut facts_d[sid],
                                        to.offset,
                                        ext,
                                        inst.immediate as u64,
                                        false
                                    ));
                                }
                                if let Some(whole) = from_addr {
                                    facts_d[slots.expect(whole.slot)].copied_out = true;
                                }
                                let copy = SlotCopy {
                                    from: from_addr.unwrap_or(SlotAddress {
                                        slot: kNoId,
                                        offset: 0,
                                    }),
                                    to: to_addr.unwrap_or(SlotAddress {
                                        slot: kNoId,
                                        offset: 0,
                                    }),
                                    bytes: inst.immediate as u64,
                                };
                                let partial = |at: SlotAddress| {
                                    at.slot != kNoId
                                        && at.offset >= 0
                                        && !(at.offset as u64 | copy.bytes).is_multiple_of(8)
                                };
                                self.partial_copy = self.partial_copy
                                    || (inst.flags & IF_VOLATILE.0 == 0
                                        && inst.immediate > 0
                                        && copy.bytes <= 16
                                        && (partial(copy.from) || partial(copy.to)));
                                if copy.from.slot != kNoId
                                    && copy.to.slot != kNoId
                                    && copy.from.slot != copy.to.slot
                                {
                                    crate::compat::cpp_try!(vector::push(&mut self.copies, copy));
                                }
                                next_instruction!();
                            }
                            Opcode::ZeroInit => {
                                let dest_addr = address_of(tmps, address_d.as_ref(), inst.ops[0]);
                                if dest_addr.is_none() {
                                    self.filled.clear();
                                }
                                if let Some(a) = dest_addr {
                                    let sid = slots.expect(a.slot);
                                    let ext = extent_of(&self.extent, inst.ops[0]);
                                    if scalar_zero(inst) {
                                        crate::compat::cpp_try!(record_access(
                                            &mut facts_d[sid],
                                            slots_d[sid].r#type,
                                            a.offset,
                                            ext,
                                            filler_type(inst.immediate as u64),
                                            3
                                        ));
                                    } else {
                                        crate::compat::cpp_try!(record_span(
                                            &mut facts_d[sid],
                                            a.offset,
                                            ext,
                                            inst.immediate as u64,
                                            false
                                        ));
                                    }
                                }
                                next_instruction!();
                            }
                            Opcode::Phi => {
                                next_instruction!();
                            }
                            Opcode::Call => {
                                Self::record_call_operands(
                                    context,
                                    b,
                                    inst,
                                    (tmps, &address_d),
                                    (slots, slots_d, &mut facts_d),
                                    (&self.extent, &mut self.filled),
                                )?;
                                next_instruction!();
                            }
                            _ => {}
                        }
                        if !is_pure(inst) {
                            self.filled.clear();
                        }
                        let Ok(()) = for_each_operand_const(b, inst, |v| {
                            escape(tmps, slots, address_d.as_ref(), facts_d.as_ref(), *v);
                            Ok::<(), Infallible>(())
                        });
                        i = inst.next;
                    }
                }
                let address_s = address_d.into_shared();
                let facts_s = facts_d.into_shared();
                for &block in layout_d {
                    let mut i = blocks_d[block].first;
                    while let Some(iid) = insts.next_link(i) {
                        let inst = &insts_d[iid];
                        if inst.op != Opcode::Phi {
                            break;
                        }
                        let Ok(()) = for_each_operand_const(b, inst, |v| {
                            escape(tmps, slots, address_s, facts_s, *v);
                            Ok::<(), Infallible>(())
                        });
                        i = inst.next;
                    }
                }
                Ok(())
            },
        )
    }

    fn record_call_operands<'t, 's>(
        context: &FunctionContext<'_>,
        b: &FunctionBody,
        inst: &Instruction,
        (tmps, address_d): (IndexSpace<'t>, &DenseSliceMut<'t, '_, SlotAddress>),
        (slots, slots_d, facts_d): (
            IndexSpace<'s>,
            DenseSlice<'s, '_, Slot>,
            &mut DenseSliceMut<'s, '_, SlotFacts>,
        ),
        (extent, filled): (&[u64], &mut Vec<SlotId>),
    ) -> Result<(), BadAlloc> {
        let program = context.program();
        let sig = program
            .call_signature(inst)
            .filter(|sig| !program.parameter_address_is_null(sig));
        filled.clear();
        for k in 0..3 {
            escape(
                tmps,
                slots,
                address_d.as_ref(),
                facts_d.as_ref(),
                inst.ops[k],
            );
        }
        let mut read = |k, v: Value| -> Result<(), BadAlloc> {
            let is_indirect_result = sig.is_some_and(|sig| {
                k < sig.parameter_count
                    && program.parameters[sig.first_parameter as usize + k as usize]
                        .metadata
                        .pass
                        == super::ir_symbol_model_h::PPM_INDIRECT_RESULT
            });
            if is_indirect_result
                && !v.is(ValueKind::Slot)
                && let Some(r) = address_of(tmps, address_d.as_ref(), v)
                && r.offset == 0
            {
                let sid = slots.expect(r.slot);
                if slots_d[sid].r#type.is_object() {
                    let bytes = storage_bytes(slots_d[sid].r#type);
                    let ext = extent_of(extent, v);
                    crate::compat::cpp_try!(record_span(&mut facts_d[sid], 0, ext, bytes, false));
                    facts_d[sid].call_written = true;
                    crate::compat::cpp_try!(record_fill(
                        &mut facts_d[sid],
                        filled,
                        r.slot,
                        0,
                        slots_d[sid].r#type,
                        bytes
                    ));
                } else {
                    facts_d[sid].candidate.set(false);
                }
            } else {
                escape(tmps, slots, address_d.as_ref(), facts_d.as_ref(), v);
            }
            Ok(())
        };
        if inst.extra_count != 0 {
            let first = inst.extra_first as usize;
            let end = inst.extra_first.wrapping_add(inst.extra_count) as usize;
            if let Some(operands) = b.operands.get(first..end) {
                for (k, &v) in operands.iter().enumerate() {
                    crate::compat::cpp_try!(read(k as u32, v));
                }
            } else {
                for k in 0..inst.extra_count {
                    let v = b.operands[inst.extra_first.wrapping_add(k) as usize];
                    crate::compat::cpp_try!(read(k, v));
                }
            }
        }

        Ok(())
    }

    fn reset_slot_analysis(&mut self, b: &FunctionBody) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.address,
            b.temps.len(),
            SlotAddress {
                slot: kNoId,
                offset: 0
            }
        ));
        self.extent.clear();
        let count = b.slots.len();
        if count > self.facts.capacity() {
            let mut facts = Vec::new();
            crate::compat::cpp_try!(facts.try_reserve_exact(count).map_err(|_| BadAlloc));
            facts.resize_with(count, SlotFacts::default);
            self.facts = facts;
        } else {
            for f in self.facts.iter_mut().take(count) {
                f.candidate.set(true);
                f.partial = false;
                f.call_written = false;
                f.copied_out = false;
                f.parameter_copy = false;
                f.zeroed = false;
                f.fills = 0;
                f.read_apart = false;
                f.direct.clear();
                f.fields.clear();
                f.recurrent.clear();
                f.indexed.clear();
                f.spans.clear();
                f.stores.clear();
                f.reads.clear();
                f.writes.clear();
                f.wholes.clear();
                f.packed = 0;
                f.whole = 0;
                f.loose = 0;
                f.forced = 0;
            }
            self.facts.resize_with(count, SlotFacts::default);
        }
        self.copies.clear();
        self.partial_copy = false;

        Ok(())
    }
}

impl<'a, 'ctx> AggregateSlots<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            function: HeldFunction::new(context),
            first_field: Vec::new(),
            analysis: SlotAnalysis::new(),
        }
    }
    fn in_place(&self, facts: &SlotFacts) -> bool {
        let fields = &facts.fields;
        let mut k = 0;
        let mut last = fields.len();
        for load in &facts.direct {
            while k < fields.len()
                && fields[k]
                    .offset
                    .wrapping_add(storage_bytes(fields[k].r#type))
                    <= load.offset
            {
                k += 1;
            }
            if k == fields.len()
                || k == last
                || load.offset < fields[k].offset
                || load.offset.wrapping_add(storage_bytes(load.r#type))
                    > fields[k]
                        .offset
                        .wrapping_add(storage_bytes(fields[k].r#type))
            {
                return false;
            }
            last = k;
        }
        facts.fills != 0
    }
    fn mark_recurrent_fields(&mut self) -> Result<(), BadAlloc> {
        let mut any = false;
        for s in 0..self.analysis.facts.len() {
            any = any
                || (self.analysis.facts[s].candidate.get()
                    && !self.analysis.facts[s].spans.is_empty()
                    && storage_bytes(self.function.body().slots[s].r#type) > 8 * kMaxFields as u64);
        }
        if !any {
            return Ok(());
        }
        // The graph is borrowed for loop discovery and dominance only;
        // scratch growth never edits it.
        crate::compat::cpp_try!(self.function.ensure_cfg());
        let mut forest = LoopForest::default();
        crate::compat::cpp_try!(find_loops(
            self.function.body(),
            &self.function.context().cfg,
            &mut forest
        ));
        for loop_ in &forest.loops {
            if loop_.latches.len() != 1 {
                continue;
            }
            for &block in &loop_.blocks {
                if !self
                    .function
                    .context()
                    .cfg
                    .dominates(block, loop_.latches[0])
                {
                    continue;
                }
                let mut i = self.function.body().blocks[block as usize].first;
                while i != kNoId {
                    let inst = self.function.body().instructions[i as usize];
                    if inst.op == Opcode::Store && inst.flags & IF_VOLATILE.0 == 0 {
                        let mut at = SlotAddress {
                            slot: kNoId,
                            offset: 0,
                        };
                        let found = if inst.ops[1].is(ValueKind::Slot) {
                            at.slot = inst.ops[1].index;
                            true
                        } else {
                            self.analysis.address_of(inst.ops[1], &mut at)
                                && self.analysis.address_extent(inst.ops[1]) == 0
                        };
                        if found {
                            let facts = &mut self.analysis.facts[at.slot as usize];
                            if facts.candidate.get()
                                && !facts.spans.is_empty()
                                && at.offset >= 0
                                && storage_bytes(
                                    self.function.body().slots[at.slot as usize].r#type,
                                ) > 8 * kMaxFields as u64
                            {
                                let offset = at.offset as u64;
                                if !facts.recurrent.contains(&offset) {
                                    if facts.recurrent.len() == kMaxFields as usize {
                                        facts.candidate.set(false);
                                    } else {
                                        crate::compat::cpp_try!(vector::push(
                                            &mut facts.recurrent,
                                            offset
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    i = self.function.body().instructions[i as usize].next;
                }
            }
        }
        Ok(())
    }
}

impl SlotAnalysis {
    fn hinted_filler(&self, slot: SlotId, gap: u64, end: u64) -> Type {
        for copy in &self.copies {
            let from = copy.from.slot == slot;
            if !from && copy.to.slot != slot {
                continue;
            }
            let this = if from { copy.from } else { copy.to };
            let other = if from { copy.to } else { copy.from };
            if (gap as i64) < this.offset
                || gap as i64 >= this.offset.wrapping_add(copy.bytes as i64)
            {
                continue;
            }
            let at = other
                .offset
                .wrapping_add(gap as i64)
                .wrapping_sub(this.offset);
            for f in &self.facts[other.slot as usize].fields {
                let bytes = storage_bytes(f.r#type);
                if f.offset as i64 == at
                    && (bytes <= 8 || f.r#type.is_vector())
                    && (bytes & bytes.wrapping_sub(1)) == 0
                    && gap.wrapping_add(bytes) <= end
                    && (gap).rem_euclid(bytes) == 0
                    && f.r#type.kind() != TypeKind::F80
                    && f.r#type.kind() != TypeKind::I1
                    && !f.r#type.is_object()
                {
                    return f.r#type;
                }
            }
        }
        Type::scalar(TypeKind::Void)
    }
    // The redundant C++ SlotFacts& is selected by slot instead. Ending each
    // field borrow before hinted_filler preserves access to the live partner
    // facts without overlapping Rust mutable/shared references.
    fn settle(&mut self, size: u64, slot: SlotId) -> Result<bool, BadAlloc> {
        let s = slot as usize;
        if self.facts[s].copied_out
            && self.facts[s].fields.is_empty()
            && size > 8 * u64::from(kMaxCopyFields)
        {
            return Ok(false);
        }
        distinct(&mut self.facts[s].fields);
        self.facts[s].partial = !self.facts[s].spans.is_empty() && size > 8 * kMaxFields as u64;
        if self.facts[s].partial && self.facts[s].recurrent.is_empty() {
            return Ok(false);
        }
        if !self.facts[s].partial
            && !self.facts[s].spans.is_empty()
            && !self.facts[s].indexed.is_empty()
        {
            return Ok(false);
        }
        if !self.facts[s].indexed.is_empty() {
            let mut ranges = Vec::new();
            for &(first, end) in &self.facts[s].indexed {
                crate::compat::cpp_try!(vector::push(
                    &mut ranges,
                    AccessRange {
                        first,
                        end,
                        indexed: true
                    }
                ));
            }
            for field in &self.facts[s].fields {
                let end = field.offset.wrapping_add(storage_bytes(field.r#type));
                if end > size || end < field.offset {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(
                    &mut ranges,
                    AccessRange {
                        first: field.offset,
                        end,
                        indexed: false
                    }
                ));
            }
            sort::sort(&mut ranges, |x, y| x.first < y.first);
            let mut count = 0usize;
            for k in 0..ranges.len() {
                let range = ranges[k];
                if count != 0 && range.first < ranges[count - 1].end {
                    ranges[count - 1].end = ranges[count - 1].end.max(range.end);
                    ranges[count - 1].indexed = ranges[count - 1].indexed || range.indexed;
                } else {
                    ranges[count] = range;
                    count += 1;
                }
            }
            self.facts[s].indexed.clear();
            for range in &ranges[..count] {
                if range.indexed {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.facts[s].indexed,
                        (range.first, range.end)
                    ));
                }
            }
            let mut kept = Vec::new();
            for field in &self.facts[s].fields {
                let ranges = &self.facts[s].indexed;
                // std::upper_bound with the source offset<range.end comparator.
                let mut first = 0;
                let mut count = ranges.len();
                while count > 0 {
                    let step = count / 2;
                    let at = first + step;
                    if !(field.offset < ranges[at].1) {
                        first = at + 1;
                        count -= step + 1;
                    } else {
                        count = step;
                    }
                }
                let overlap = first != ranges.len()
                    && ranges[first].0 < field.offset.wrapping_add(storage_bytes(field.r#type));
                if !overlap {
                    crate::compat::cpp_try!(vector::push(&mut kept, *field));
                }
            }
            mem::swap(&mut self.facts[s].fields, &mut kept);
            self.facts[s].wholes.clear();
        }
        self.settle_slot_fields(size, slot, s)
    }

    fn settle_slot_fields(&mut self, size: u64, slot: SlotId, s: usize) -> Result<bool, BadAlloc> {
        for wi in 0..self.facts[s].wholes.len() {
            if self.facts[s].partial {
                break;
            }
            let w = self.facts[s].wholes[wi];
            let mut shared = false;
            for f in &self.facts[s].fields {
                shared = shared
                    || (f.offset < w.0.wrapping_add(8)
                        && f.offset.wrapping_add(storage_bytes(f.r#type)) > w.0
                        && !(f.offset == w.0
                            && (f.r#type.kind() == TypeKind::I64
                                || f.r#type.kind() == TypeKind::F64)));
            }
            if !shared || w.0 / 8 >= 64 || w.0.wrapping_add(8) > size {
                continue;
            }
            self.facts[s].forced |= 1u64 << (w.0 / 8);
        }
        if self.facts[s].forced != 0 {
            let forced_bits = self.facts[s].forced;
            let forced = |offset: u64| offset / 8 < 64 && ((forced_bits >> (offset / 8)) & 1) != 0;
            let mut kept = Vec::new();
            for f in &self.facts[s].fields {
                if !(f.r#type.kind() == TypeKind::I64 && f.offset % 8 == 0 && forced(f.offset)) {
                    crate::compat::cpp_try!(vector::push(&mut kept, *f));
                }
            }
            mem::swap(&mut self.facts[s].fields, &mut kept);
            let mut stores = Vec::new();
            for w in &self.facts[s].stores {
                if !(w.1.wrapping_sub(w.0) == 8 && w.0 % 8 == 0 && forced(w.0)) {
                    crate::compat::cpp_try!(vector::push(&mut stores, *w));
                }
            }
            mem::swap(&mut self.facts[s].stores, &mut stores);
            for k in 0..self.facts[s].wholes.len() {
                let w = self.facts[s].wholes[k];
                if forced(w.0) {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.facts[s].spans,
                        (w.0, w.0.wrapping_add(8)),
                    ));
                    if w.1 {
                        crate::compat::cpp_try!(vector::push(
                            &mut self.facts[s].reads,
                            (w.0, w.0.wrapping_add(8)),
                        ));
                    }
                }
            }
        }
        if !crate::compat::cpp_try!(widen_integer_fields(&mut self.facts[s], size)) {
            return Ok(false);
        }
        sort::sort(&mut self.facts[s].fields, |x, y| x.offset < y.offset);
        let mut unique: Vec<Field> = Vec::new();
        for f in &self.facts[s].fields {
            let end = f.offset.wrapping_add(storage_bytes(f.r#type));
            if end > size || storage_bytes(f.r#type) == 0 {
                return Ok(false);
            }
            if !unique.is_empty() && unique.last().unwrap().offset == f.offset {
                if integer_twins(unique.last().unwrap().r#type, f.r#type) {
                    continue;
                }
                if float_twins(unique.last().unwrap().r#type, f.r#type) {
                    if f.r#type.is_float() {
                        unique.last_mut().unwrap().r#type = f.r#type;
                    }
                    continue;
                }
                if unique.last().unwrap().r#type != f.r#type {
                    return Ok(false);
                }
                continue;
            }
            if !unique.is_empty()
                && unique
                    .last()
                    .unwrap()
                    .offset
                    .wrapping_add(storage_bytes(unique.last().unwrap().r#type))
                    > f.offset
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::push(&mut unique, *f));
        }
        if self.facts[s].partial {
            unique.retain(|f| self.facts[s].recurrent.contains(&f.offset));
        }
        for span in &self.facts[s].spans {
            if span.1 > size {
                return Ok(false);
            }
            for f in &unique {
                if f.r#type.kind() == TypeKind::F80
                    && f.offset < span.1
                    && f.offset.wrapping_add(16) > span.0
                {
                    return Ok(false);
                }
            }
            if self.facts[s].partial {
                for f in &unique {
                    if f.offset < span.1
                        && f.offset.wrapping_add(storage_bytes(f.r#type)) > span.0
                        && (f.offset < span.0
                            || f.offset.wrapping_add(storage_bytes(f.r#type)) > span.1)
                    {
                        return Ok(false);
                    }
                }
                continue;
            }
            let mut at = span.0;
            let mut fill = Vec::new();
            for f in &unique {
                let end = f.offset.wrapping_add(storage_bytes(f.r#type));
                if end <= at || f.offset >= span.1 {
                    continue;
                }
                if f.offset < at || end > span.1 {
                    return Ok(false);
                }
                let mut gap = at;
                while gap < f.offset {
                    let hint = self.hinted_filler(slot, gap, f.offset);
                    let mut bytes = if hint.is_void() {
                        8
                    } else {
                        storage_bytes(hint)
                    };
                    while bytes > 1 && (gap % bytes != 0 || gap.wrapping_add(bytes) > f.offset) {
                        bytes /= 2;
                    }
                    crate::compat::cpp_try!(vector::push(
                        &mut fill,
                        Field {
                            offset: gap,
                            r#type: if hint.is_void() {
                                filler_type(bytes)
                            } else {
                                hint
                            },
                            packed: false,
                        },
                    ));
                    gap = gap.wrapping_add(bytes);
                    if unique.len() + fill.len() > kMaxFields as usize {
                        return Ok(false);
                    }
                }
                at = end;
            }
            let mut gap = at;
            while gap < span.1 {
                let hint = self.hinted_filler(slot, gap, span.1);
                let mut bytes = if hint.is_void() {
                    8
                } else {
                    storage_bytes(hint)
                };
                while bytes > 1 && (gap % bytes != 0 || gap.wrapping_add(bytes) > span.1) {
                    bytes /= 2;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut fill,
                    Field {
                        offset: gap,
                        r#type: if hint.is_void() {
                            filler_type(bytes)
                        } else {
                            hint
                        },
                        packed: false,
                    },
                ));
                gap = gap.wrapping_add(bytes);
                if unique.len() + fill.len() > kMaxFields as usize {
                    return Ok(false);
                }
            }
            crate::compat::cpp_try!(vector::insert_copy(&mut unique, &fill));
            sort::sort(&mut unique, |x, y| x.offset < y.offset);
        }
        if unique.is_empty() || unique.len() > kMaxFields as usize {
            return Ok(false);
        }
        mem::swap(&mut self.facts[s].fields, &mut unique);
        Ok(true)
    }
}

impl<'a, 'ctx> AggregateSlots<'a, 'ctx> {
    fn packable(facts: &mut SlotFacts, size: u64) -> u64 {
        let mut mask = 0;
        let mut start = 0u64;
        while start < size && start / 8 < 64 {
            let end = start.wrapping_add(8).min(size);
            let width = end.wrapping_sub(start);
            if width != 2 && width != 4 && width != 8 {
                start = start.wrapping_add(8);
                continue;
            }
            let mut inside = 0u32;
            let mut ok = true;
            let mut integers = true;
            for f in &facts.fields {
                let f_end = f.offset.wrapping_add(storage_bytes(f.r#type));
                if f_end <= start || f.offset >= end {
                    continue;
                }
                let k = f.r#type.kind();
                ok = ok
                    && f.offset >= start
                    && f_end <= end
                    && ((k >= TypeKind::I1 && k <= TypeKind::I64)
                        || f.r#type.is_pointer()
                        || k == TypeKind::F32
                        || k == TypeKind::F64);
                integers = integers && k != TypeKind::F32 && k != TypeKind::F64;
                inside = inside.wrapping_add(1);
            }
            let mut loose = ok && integers && inside >= 1;
            let mut stored = false;
            let mut read = false;
            for w in &facts.stores {
                stored = stored || (w.1 > start && w.0 < end);
            }
            for w in &facts.reads {
                read = read || (w.0 <= start && w.1 >= end);
            }
            let forced = ((facts.forced >> (start / 8)) & 1) != 0;
            ok = ok && (forced || !stored || (read && inside >= 3));
            for w in &facts.spans {
                let apart = w.1 <= start || w.0 >= end || (w.0 <= start && w.1 >= end);
                ok = ok && apart;
                loose = loose && apart;
            }
            let mut whole = false;
            for f in &facts.fields {
                whole =
                    whole || (f.offset == start && f.r#type.kind() == filler_type(width).kind());
            }
            if inside == 1 && whole {
                mask |= 1u64 << (start / 8);
                facts.whole |= 1u64 << (start / 8);
            } else if ok && (inside >= 2 || (forced && inside >= 1)) {
                mask |= 1u64 << (start / 8);
            } else if loose {
                facts.loose |= 1u64 << (start / 8);
            }
            start = start.wrapping_add(8);
        }
        mask
    }
    fn agree_packing(&mut self, settled: &[u8]) {
        let bit = |offset: u64| {
            if offset / 8 < 64 {
                1u64 << (offset / 8)
            } else {
                0
            }
        };
        let mut changed = true;
        while changed {
            changed = false;
            for copy in &self.analysis.copies {
                let x = copy.from.slot as usize;
                let y = copy.to.slot as usize;
                if settled[x] == 0 && settled[y] != 0 {
                    let before = self.analysis.facts[y].packed;
                    for k in 0..self.analysis.facts[x].stores.len() {
                        let w = self.analysis.facts[x].stores[k];
                        let mut a = w.0.max(copy.from.offset as u64);
                        while a < w.1 && a < (copy.from.offset as u64).wrapping_add(copy.bytes) {
                            self.analysis.facts[y].packed &= !bit(a
                                .wrapping_sub(copy.from.offset as u64)
                                .wrapping_add(copy.to.offset as u64));
                            a = a.wrapping_add(1);
                        }
                    }
                    changed = changed || self.analysis.facts[y].packed != before;
                    continue;
                }
                if settled[x] == 0 || settled[y] == 0 {
                    continue;
                }
                for rel in 0..copy.bytes {
                    let a = (copy.from.offset as u64).wrapping_add(rel);
                    let b = (copy.to.offset as u64).wrapping_add(rel);
                    let px = self.analysis.facts[x].packed & bit(a) != 0;
                    let py = self.analysis.facts[y].packed & bit(b) != 0;
                    if !(px || py) || (px == py && a % 8 == b % 8) {
                        continue;
                    }
                    let open = if px { y } else { x };
                    let held = if px {
                        self.analysis.facts[x].whole & bit(a)
                    } else {
                        self.analysis.facts[y].whole & bit(b)
                    };
                    let at = bit(if px { b } else { a });
                    if px != py
                        && a % 8 == b % 8
                        && held != 0
                        && self.analysis.facts[open].loose & at != 0
                    {
                        self.analysis.facts[open].packed |= at;
                        self.analysis.facts[open].whole |= at;
                        self.analysis.facts[open].loose &= !at;
                    } else {
                        self.analysis.facts[x].packed &= !bit(a);
                        self.analysis.facts[y].packed &= !bit(b);
                        self.analysis.facts[x].loose &= !bit(a);
                        self.analysis.facts[y].loose &= !bit(b);
                    }
                    changed = true;
                }
            }
        }
    }
    fn pack(facts: &mut SlotFacts) -> Result<(), BadAlloc> {
        if facts.packed == 0 {
            return Ok(());
        }
        let mut fields: Vec<Field> = Vec::new();
        for f in &facts.fields {
            let start = f.offset / 8 * 8;
            if start / 8 >= 64 || facts.packed & (1u64 << (start / 8)) == 0 {
                crate::compat::cpp_try!(vector::push(&mut fields, *f));
                continue;
            }
            if !fields.is_empty()
                && fields.last().unwrap().packed
                && fields.last().unwrap().offset == start
            {
                continue;
            }
            let mut end = start;
            for g in &facts.fields {
                if g.offset / 8 * 8 == start {
                    end = end.max(g.offset.wrapping_add(storage_bytes(g.r#type)));
                }
            }
            let mut width = 2;
            while width < end.wrapping_sub(start) {
                width *= 2;
            }
            crate::compat::cpp_try!(vector::push(
                &mut fields,
                Field {
                    offset: start,
                    r#type: filler_type(width),
                    packed: true,
                },
            ));
        }
        mem::swap(&mut facts.fields, &mut fields);
        Ok(())
    }
    fn packed_field(&self, slot: SlotId, offset: u64) -> u32 {
        let fields = &self.analysis.facts[slot as usize].fields;
        let mut k = 0;
        while !(fields[k].offset <= offset
            && offset
                < fields[k]
                    .offset
                    .wrapping_add(storage_bytes(fields[k].r#type)))
        {
            k += 1;
        }
        k as u32
    }
    fn load_packed(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        slot: SlotId,
        offset: u64,
    ) -> Result<(), BadAlloc> {
        // Snapshot the original instruction and field before emit can grow
        // body vectors; no reference spans growth.
        let k = self.packed_field(slot, offset);
        let original = self.function.body().instructions[id as usize];
        let f = self.analysis.facts[slot as usize].fields[k as usize];
        let wide = f.r#type;
        let mut load = make_instruction(Opcode::Load, wide);
        load.ops[0] = Value::slot(self.first_field[slot as usize].wrapping_add(k));
        load.location = original.location;
        *prev = crate::compat::cpp_try!(self.emit(block, *prev, load, wide));
        let mut bits = Value::temp(self.function.body().instructions[*prev as usize].result);
        if offset > f.offset {
            let mut shift = make_instruction(Opcode::Binary, wide);
            shift.sub = BinaryOp::UShr.0;
            shift.ops[0] = bits;
            shift.ops[1] = crate::compat::cpp_try!(integer_value(
                self.function.body_mut(),
                integer_literal(8u64.wrapping_mul(offset.wrapping_sub(f.offset)) as i64),
            ));
            shift.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, shift, wide));
            bits = Value::temp(self.function.body().instructions[*prev as usize].result);
        }
        if original.r#type.kind() == TypeKind::I128 && offset == f.offset {
            let wide128 = original.r#type;
            let mut lo_ext = make_instruction(Opcode::Convert, wide128);
            lo_ext.sub = ConvertOp::ZExt.0;
            lo_ext.ops[0] = bits;
            set_convert_source_type(&mut lo_ext, wide);
            lo_ext.location = original.location;
            *prev = self.emit(block, *prev, lo_ext, wide128)?;
            let lo_w = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut high = make_instruction(Opcode::Load, wide);
            high.ops[0] = Value::slot(self.first_field[slot as usize] + k + 1);
            high.location = original.location;
            *prev = self.emit(block, *prev, high, wide)?;
            let hi_v = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut hi_ext = make_instruction(Opcode::Convert, wide128);
            hi_ext.sub = ConvertOp::ZExt.0;
            hi_ext.ops[0] = hi_v;
            set_convert_source_type(&mut hi_ext, wide);
            hi_ext.location = original.location;
            *prev = self.emit(block, *prev, hi_ext, wide128)?;
            let hi_w = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut shift = make_instruction(Opcode::Binary, wide128);
            shift.sub = BinaryOp::Shl.0;
            shift.ops[0] = hi_w;
            shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(64))?;
            shift.location = original.location;
            *prev = self.emit(block, *prev, shift, wide128)?;
            let hi_s = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut merge = make_instruction(Opcode::Binary, wide128);
            merge.sub = BinaryOp::Or.0;
            merge.ops[0] = lo_w;
            merge.ops[1] = hi_s;
            merge.location = original.location;
            merge.result = original.result;
            merge.next = original.next;
            self.function.body_mut().instructions[id as usize] = merge;
            return Ok(());
        }
        // The shift above extracted the low half. Merge the low 32 bits
        // of the next word into the upper half of the result.
        if original.r#type.kind() == TypeKind::I64 && offset == f.offset + 4 {
            let mut high = make_instruction(Opcode::Load, wide);
            high.ops[0] = Value::slot(self.first_field[slot as usize] + k + 1);
            high.location = original.location;
            *prev = self.emit(block, *prev, high, wide)?;
            let mut shift = make_instruction(Opcode::Binary, wide);
            shift.sub = BinaryOp::Shl.0;
            shift.ops[0] = Value::temp(self.function.body().instructions[*prev as usize].result);
            shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(32))?;
            shift.location = original.location;
            *prev = self.emit(block, *prev, shift, wide)?;
            let mut merge = make_instruction(Opcode::Binary, wide);
            merge.sub = BinaryOp::Or.0;
            merge.ops[0] = bits;
            merge.ops[1] = Value::temp(self.function.body().instructions[*prev as usize].result);
            merge.location = original.location;
            merge.result = original.result;
            merge.next = original.next;
            self.function.body_mut().instructions[id as usize] = merge;
            return Ok(());
        }
        let bit_view = original.r#type.is_pointer()
            || original.r#type.kind() == TypeKind::F32
            || original.r#type.kind() == TypeKind::F64;
        if bit_view && storage_bytes(original.r#type) < storage_bytes(wide) {
            let word = filler_type(storage_bytes(original.r#type));
            let mut trunc = make_instruction(Opcode::Convert, word);
            trunc.sub = ConvertOp::Trunc.0;
            trunc.ops[0] = bits;
            set_convert_source_type(&mut trunc, wide);
            trunc.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, trunc, word));
            bits = Value::temp(self.function.body().instructions[*prev as usize].result);
        }
        let mut narrow = make_instruction(Opcode::Convert, original.r#type);
        narrow.sub = ConvertOp::Trunc.0;
        narrow.ops[0] = bits;
        set_convert_source_type(&mut narrow, wide);
        // An i1 occupies a full byte but a load observes only its low bit.
        if bit_view
            || (original.r#type.kind() != TypeKind::I1
                && storage_bytes(original.r#type) == storage_bytes(wide))
        {
            narrow.op = Opcode::Copy;
            narrow.sub = 0;
            narrow.immediate = 0;
        }
        narrow.result = original.result;
        narrow.next = original.next;
        narrow.location = original.location;
        self.function.body_mut().instructions[id as usize] = narrow;
        Ok(())
    }
    fn store_packed(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        slot: SlotId,
        offset: u64,
    ) -> Result<(), BadAlloc> {
        let original = self.function.body().instructions[id as usize];
        if original.r#type.kind() == TypeKind::I128 && offset.is_multiple_of(8) {
            let k = self.packed_field(slot, offset);
            let word = self.analysis.facts[slot as usize].fields[k as usize].r#type;
            let lo_slot = Value::slot(self.first_field[slot as usize].wrapping_add(k));
            let hi_slot = Value::slot(self.first_field[slot as usize].wrapping_add(k + 1));
            let (lo_val, hi_val) = if original.ops[0].is(ValueKind::Integer) {
                let lit = self.function.body().literals[original.ops[0].index as usize];
                let lo = integer_value(self.function.body_mut(), integer_literal(lit.low as i64))?;
                let hi = integer_value(self.function.body_mut(), integer_literal(lit.high as i64))?;
                (lo, hi)
            } else {
                let mut lo_tr = make_instruction(Opcode::Convert, word);
                lo_tr.sub = ConvertOp::Trunc.0;
                lo_tr.ops[0] = original.ops[0];
                set_convert_source_type(&mut lo_tr, original.r#type);
                lo_tr.location = original.location;
                *prev = self.emit(block, *prev, lo_tr, word)?;
                let lo = Value::temp(self.function.body().instructions[*prev as usize].result);
                let mut shift = make_instruction(Opcode::Binary, original.r#type);
                shift.sub = BinaryOp::UShr.0;
                shift.ops[0] = original.ops[0];
                shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(64))?;
                shift.location = original.location;
                *prev = self.emit(block, *prev, shift, original.r#type)?;
                let shifted = Value::temp(self.function.body().instructions[*prev as usize].result);
                let mut hi_tr = make_instruction(Opcode::Convert, word);
                hi_tr.sub = ConvertOp::Trunc.0;
                hi_tr.ops[0] = shifted;
                set_convert_source_type(&mut hi_tr, original.r#type);
                hi_tr.location = original.location;
                *prev = self.emit(block, *prev, hi_tr, word)?;
                let hi = Value::temp(self.function.body().instructions[*prev as usize].result);
                (lo, hi)
            };
            let mut lo_st = make_instruction(Opcode::Store, word);
            lo_st.ops[0] = lo_val;
            lo_st.ops[1] = lo_slot;
            lo_st.location = original.location;
            *prev = self.emit(block, *prev, lo_st, Type::scalar(TypeKind::Void))?;
            let mut hi_st = make_instruction(Opcode::Store, word);
            hi_st.ops[0] = hi_val;
            hi_st.ops[1] = hi_slot;
            hi_st.location = original.location;
            hi_st.next = original.next;
            self.function.body_mut().instructions[id as usize] = hi_st;
            return Ok(());
        }
        if original.r#type.kind() == TypeKind::I64 && offset % 8 == 4 {
            // Reuse the masked store for both halves. The first shift
            // discards the high bits and the second zeroes them.
            let low = self.emit(block, *prev, original, Type::scalar(TypeKind::Void))?;
            self.store_packed_part(block, prev, low, slot, offset, 32)?;
            *prev = low;
            let mut shift = make_instruction(Opcode::Binary, original.r#type);
            shift.sub = BinaryOp::UShr.0;
            shift.ops[0] = original.ops[0];
            shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(32))?;
            shift.location = original.location;
            *prev = self.emit(block, *prev, shift, original.r#type)?;
            let high = Value::temp(self.function.body().instructions[*prev as usize].result);
            self.function.body_mut().instructions[id as usize].ops[0] = high;
            return self.store_packed_part(block, prev, id, slot, offset + 4, 32);
        }
        let bits = 8u64.wrapping_mul(storage_bytes(original.r#type)) as u32;
        self.store_packed_part(block, prev, id, slot, offset, bits)
    }

    fn store_packed_part(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        slot: SlotId,
        offset: u64,
        bits: u32,
    ) -> Result<(), BadAlloc> {
        // Retain only Copy records across literal/instruction growth. The
        // source binary lambda receives this pass and prev explicitly,
        // avoiding a captured mutable borrow that would overlap surrounding
        // emits.
        let k = self.packed_field(slot, offset);
        let original = self.function.body().instructions[id as usize];
        let f = self.analysis.facts[slot as usize].fields[k as usize];
        let wide = f.r#type;
        let shift = 8u64.wrapping_mul(offset.wrapping_sub(f.offset)) as u32;
        let mask = (if bits >= 64 {
            u64::MAX
        } else {
            (1u64 << bits).wrapping_sub(1)
        }) << shift;
        let start = f.offset;
        let end = start.wrapping_add(storage_bytes(wide));
        let mut written = 0u64;
        for w in &self.analysis.facts[slot as usize].writes {
            for at in w.0.max(start)..w.1.min(end) {
                written |= 0xffu64 << (8 * at.wrapping_sub(start));
            }
        }
        let keep = !mask & written;
        let field = Value::slot(self.first_field[slot as usize].wrapping_add(k));
        let binary = |this: &mut Self,
                      prev: &mut InstId,
                      op: BinaryOp,
                      a: Value,
                      b: Value|
         -> Result<Value, BadAlloc> {
            let mut inst = make_instruction(Opcode::Binary, wide);
            inst.sub = op.0;
            inst.ops[0] = a;
            inst.ops[1] = b;
            inst.location = original.location;
            *prev = crate::compat::cpp_try!(this.emit(block, *prev, inst, wide));
            Ok(Value::temp(
                this.function.body().instructions[*prev as usize].result,
            ))
        };
        let mut merged = Value::none();
        if keep != 0 {
            let mut load = make_instruction(Opcode::Load, wide);
            load.ops[0] = field;
            load.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, load, wide));
            let a = Value::temp(self.function.body().instructions[*prev as usize].result);
            let v = crate::compat::cpp_try!(integer_value(
                self.function.body_mut(),
                integer_literal(keep as i64),
            ));
            merged = crate::compat::cpp_try!(binary(self, prev, BinaryOp::And, a, v));
        }
        let v = original.ops[0];
        if v.is(ValueKind::Integer) {
            let low = self.function.body().literals[v.index as usize].low;
            let low = if original.r#type.kind() == TypeKind::I1 {
                low & 1
            } else {
                low
            };
            let put = (low << shift) & mask;
            if merged.is(ValueKind::None) {
                merged = crate::compat::cpp_try!(integer_value(
                    self.function.body_mut(),
                    integer_literal(put as i64),
                ));
            } else if put != 0 {
                let value = crate::compat::cpp_try!(integer_value(
                    self.function.body_mut(),
                    integer_literal(put as i64),
                ));
                merged = crate::compat::cpp_try!(binary(self, prev, BinaryOp::Or, merged, value,));
            }
        } else {
            let mut bits_value = v;
            let mut bits_type = original.r#type;
            if original.r#type.is_pointer()
                || original.r#type.kind() == TypeKind::F32
                || original.r#type.kind() == TypeKind::F64
            {
                bits_type = filler_type(storage_bytes(original.r#type));
                let mut bits_copy = make_instruction(Opcode::Copy, bits_type);
                bits_copy.ops[0] = v;
                bits_copy.location = original.location;
                *prev = crate::compat::cpp_try!(self.emit(block, *prev, bits_copy, bits_type));
                bits_value = Value::temp(self.function.body().instructions[*prev as usize].result);
            }
            // A store can take an integer wider than its declared width.
            // Preserve the truncation before zero-extending the stored bit.
            if bits_type.kind() == TypeKind::I1 && v.is(ValueKind::Temp) {
                let from = self.function.body().temps[v.index as usize].r#type;
                if from != bits_type {
                    let mut bit = make_instruction(Opcode::Convert, bits_type);
                    bit.sub = ConvertOp::Trunc.0;
                    bit.ops[0] = v;
                    bit.location = original.location;
                    set_convert_source_type(&mut bit, from);
                    *prev = self.emit(block, *prev, bit, bits_type)?;
                    bits_value =
                        Value::temp(self.function.body().instructions[*prev as usize].result);
                }
            }
            let mut widen = make_instruction(Opcode::Convert, wide);
            widen.sub = ConvertOp::ZExt.0;
            widen.ops[0] = bits_value;
            set_convert_source_type(&mut widen, bits_type);
            // An i1 store overwrites the byte, including the upper seven bits.
            if original.r#type.kind() != TypeKind::I1
                && storage_bytes(original.r#type) == storage_bytes(wide)
            {
                widen.op = Opcode::Copy;
                widen.sub = 0;
                widen.immediate = 0;
            }
            widen.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, widen, wide));
            let mut placed = Value::temp(self.function.body().instructions[*prev as usize].result);
            if shift != 0 {
                let value = crate::compat::cpp_try!(integer_value(
                    self.function.body_mut(),
                    integer_literal(shift as i64),
                ));
                placed = crate::compat::cpp_try!(binary(self, prev, BinaryOp::Shl, placed, value,));
            }
            merged = if merged.is(ValueKind::None) {
                placed
            } else {
                crate::compat::cpp_try!(binary(self, prev, BinaryOp::Or, merged, placed,))
            };
        }
        let mut store = original;
        store.r#type = wide;
        store.flags &= !IF_TYPED.0;
        store.ops[0] = merged;
        store.ops[1] = field;
        self.function.body_mut().instructions[id as usize] = store;
        Ok(())
    }
    fn field_slot(&self, slot: SlotId, offset: u64) -> Value {
        let fields = &self.analysis.facts[slot as usize].fields;
        for (k, f) in fields.iter().enumerate() {
            if f.offset == offset {
                return Value::slot(self.first_field[slot as usize].wrapping_add(k as u32));
            }
        }
        Value::none()
    }
    fn emit(
        &mut self,
        block: BlockId,
        after: InstId,
        inst: Instruction,
        result: Type,
    ) -> Result<InstId, BadAlloc> {
        // Publish the instruction before its temp, then link only after both
        // allocations succeed, matching partial failure state.
        let body = self.function.body_mut();
        let id = append_instruction(&mut *body, inst);
        let id = crate::compat::cpp_try!(id);
        if !result.is_void() {
            let temp = crate::compat::cpp_try!(append_temp(body, result, id));
            body.instructions[id as usize].result = temp;
        }
        insert_after(body, block, after, id);
        Ok(id)
    }
    fn pointer_at(
        &mut self,
        block: BlockId,
        after: &mut InstId,
        mut base: Value,
        offset: i64,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        // Original values are Copy; literal and instruction growth never
        // invalidate a retained reference.
        if base.is(ValueKind::Slot) {
            let mut addr = make_instruction(Opcode::Addr, self.function.body().pointer_type());
            addr.ops[0] = base;
            addr.location = location;
            *after = crate::compat::cpp_try!(self.emit(
                block,
                *after,
                addr,
                self.function.body().pointer_type(),
            ));
            base = Value::temp(self.function.body().instructions[*after as usize].result);
        }
        if offset == 0 {
            return Ok(base);
        }
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.sub = super::ir_symbol_model_h::IPK_FIELD.0;
        index.ops[0] = base;
        index.ops[1] = crate::compat::cpp_try!(integer_value(
            self.function.body_mut(),
            integer_literal(offset)
        ));
        index.location = location;
        *after = crate::compat::cpp_try!(self.emit(
            block,
            *after,
            index,
            self.function.body().pointer_type(),
        ));
        Ok(Value::temp(
            self.function.body().instructions[*after as usize].result,
        ))
    }
    fn expand_copy(
        &mut self,
        block: BlockId,
        prev: InstId,
        inst: &Instruction,
        last: &mut InstId,
    ) -> Result<(), BadAlloc> {
        // inst is an external snapshot, never an element invalidated by
        // growth. Walk the facts by index and copy each Field before emits; no
        // pass-field borrow spans a mutable method.
        let mut at = prev;
        let bytes = inst.immediate as u64;
        let mut src = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        let mut dst = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        let split = |this: &Self, v: Value, a: &mut SlotAddress| {
            if v.is(ValueKind::Slot) {
                *a = SlotAddress {
                    slot: v.index,
                    offset: 0,
                };
            } else if !this.analysis.address_of(v, a) {
                return false;
            }
            this.first_field[a.slot as usize] != kNoId
        };
        let zero = inst.op == Opcode::ZeroInit;
        let dst_value = if zero { inst.ops[0] } else { inst.ops[1] };
        let mut source = if zero { Value::none() } else { inst.ops[0] };
        if !zero
            && source.is(ValueKind::Temp)
            && self.function.body().temps[source.index as usize]
                .r#type
                .is_object()
        {
            let temporary = self.function.body().slots.len() as SlotId;
            let r#type = self.function.body().temps[source.index as usize].r#type;
            crate::compat::cpp_try!(vector::push(
                &mut self.function.body_mut().slots,
                Slot {
                    name: 0,
                    kind: SlotKind::Aggregate,
                    index: 0,
                    reserved: 0,
                    r#type,
                },
            ));
            let mut addr = make_instruction(Opcode::Addr, self.function.body().pointer_type());
            addr.ops[0] = Value::slot(temporary);
            addr.location = inst.location;
            at = crate::compat::cpp_try!(self.emit(
                block,
                at,
                addr,
                self.function.body().pointer_type(),
            ));
            let mut copy = *inst;
            copy.next = kNoId;
            copy.ops[1] = Value::temp(self.function.body().instructions[at as usize].result);
            at = crate::compat::cpp_try!(self.emit(block, at, copy, Type::scalar(TypeKind::Void),));
            source = copy.ops[1];
        }
        let src_split = !zero && split(self, source, &mut src);
        let dst_split = split(self, dst_value, &mut dst);
        let lead = if dst_split { dst } else { src };
        let mut covered = 0u64;
        let residual = |this: &mut Self,
                        at: &mut InstId,
                        covered: u64,
                        end: u64|
         -> Result<(), BadAlloc> {
            if end <= covered {
                return Ok(());
            }
            let mut copy = *inst;
            copy.next = kNoId;
            copy.immediate = end.wrapping_sub(covered) as i64;
            copy.sub = 0;
            let to = crate::compat::cpp_try!(this.pointer_at(
                block,
                at,
                dst_value,
                covered as i64,
                inst.location
            ));
            copy.ops[0] = if zero {
                to
            } else {
                crate::compat::cpp_try!(this.pointer_at(
                    block,
                    at,
                    source,
                    covered as i64,
                    inst.location
                ))
            };
            if !zero {
                copy.ops[1] = to;
            }
            *at =
                crate::compat::cpp_try!(this.emit(block, *at, copy, Type::scalar(TypeKind::Void)));
            Ok(())
        };
        for k in 0..self.analysis.facts[lead.slot as usize].fields.len() {
            let f = self.analysis.facts[lead.slot as usize].fields[k];
            if f.offset < lead.offset as u64
                || f.offset.wrapping_add(storage_bytes(f.r#type))
                    > (lead.offset as u64).wrapping_add(bytes)
            {
                continue;
            }
            let rel = (f.offset as i64).wrapping_sub(lead.offset);
            crate::compat::cpp_try!(residual(self, &mut at, covered, rel as u64));

            let value = if zero && f.r#type.is_vector() {
                let mut clear = make_instruction(Opcode::Vector, f.r#type);
                clear.sub = VectorOp::Pzero.0;
                clear.location = inst.location;
                at = crate::compat::cpp_try!(self.emit(block, at, clear, f.r#type));
                Value::temp(self.function.body().instructions[at as usize].result)
            } else if zero {
                if f.r#type.is_float() {
                    crate::compat::cpp_try!(literal_value(
                        self.function.body_mut(),
                        ValueKind::Float,
                        f.r#type.kind(),
                        Literal { low: 0, high: 0 },
                    ))
                } else {
                    crate::compat::cpp_try!(integer_value(
                        self.function.body_mut(),
                        Literal { low: 0, high: 0 },
                    ))
                }
            } else {
                let mut load = make_instruction(Opcode::Load, f.r#type);
                load.location = inst.location;
                let field = if src_split {
                    self.field_slot(src.slot, src.offset.wrapping_add(rel) as u64)
                } else {
                    Value::none()
                };
                load.ops[0] = if !field.is(ValueKind::None) {
                    field
                } else {
                    crate::compat::cpp_try!(self.pointer_at(
                        block,
                        &mut at,
                        source,
                        rel,
                        inst.location,
                    ))
                };
                at = crate::compat::cpp_try!(self.emit(block, at, load, f.r#type));
                Value::temp(self.function.body().instructions[at as usize].result)
            };
            let mut store = make_instruction(Opcode::Store, f.r#type);
            store.location = inst.location;
            store.ops[0] = value;
            let field = if dst_split {
                self.field_slot(dst.slot, dst.offset.wrapping_add(rel) as u64)
            } else {
                Value::none()
            };
            store.ops[1] = if !field.is(ValueKind::None) {
                field
            } else {
                crate::compat::cpp_try!(self.pointer_at(
                    block,
                    &mut at,
                    dst_value,
                    rel,
                    inst.location,
                ))
            };
            at =
                crate::compat::cpp_try!(self.emit(block, at, store, Type::scalar(TypeKind::Void),));
            covered = (rel as u64).wrapping_add(storage_bytes(f.r#type));
        }
        crate::compat::cpp_try!(residual(self, &mut at, covered, bytes));
        *last = at;
        Ok(())
    }
    fn rewrite(&mut self) -> Result<(), BadAlloc> {
        // Snapshot each original instruction before growth, reload links by
        // ID, and retain signatures only in the program (which this pass
        // never edits).
        let mut bi = 0;
        while bi < self.function.body().layout.len() {
            let block = self.function.body().layout[bi];
            let mut prev = kNoId;
            let mut i = self.function.body().blocks[block as usize].first;
            while i != kNoId {
                let mut inst = self.function.body().instructions[i as usize];
                let next = inst.next;
                let clear = scalar_zero(&inst);
                if clear {
                    inst.r#type = filler_type(inst.immediate as u64);
                    inst.op = Opcode::Store;
                    inst.ops[1] = inst.ops[0];
                    inst.ops[0] = Value::none();
                    inst.immediate = 0;
                    inst.sub = 0;
                }
                let mut a = SlotAddress {
                    slot: kNoId,
                    offset: 0,
                };
                let load = inst.op == Opcode::Load;
                let store = inst.op == Opcode::Store;
                if load || store {
                    let storage = inst.ops[if load { 0 } else { 1 }];
                    if storage.is(ValueKind::Slot) {
                        a = SlotAddress {
                            slot: storage.index,
                            offset: 0,
                        };
                    } else if !self.analysis.address_of(storage, &mut a) {
                        a.slot = kNoId;
                    }
                    if a.slot != kNoId
                        && self.first_field[a.slot as usize] != kNoId
                        && (!storage.is(ValueKind::Temp)
                            || self.analysis.address_extent(storage) == 0)
                    {
                        if clear {
                            inst.ops[0] = crate::compat::cpp_try!(integer_value(
                                self.function.body_mut(),
                                Literal { low: 0, high: 0 }
                            ));
                            self.function.body_mut().instructions[i as usize] = inst;
                        }
                        let offset = a.offset as u64;
                        let mut packed = false;
                        for f in &self.analysis.facts[a.slot as usize].fields {
                            packed = packed
                                || (f.packed
                                    && f.offset <= offset
                                    && offset < f.offset.wrapping_add(storage_bytes(f.r#type))
                                    && !(f.offset == offset && f.r#type == inst.r#type));
                        }
                        if packed {
                            if load {
                                crate::compat::cpp_try!(
                                    self.load_packed(block, &mut prev, i, a.slot, offset)
                                );
                            } else {
                                crate::compat::cpp_try!(
                                    self.store_packed(block, &mut prev, i, a.slot, offset)
                                );
                            }
                            prev = i;
                            i = next;
                            continue;
                        }
                        let field = self.field_slot(a.slot, offset);
                        if !field.is(ValueKind::None) {
                            self.function.body_mut().instructions[i as usize].ops
                                [if load { 0 } else { 1 }] = field;
                        }
                    }
                } else if inst.op == Opcode::Call {
                    let program = self.function.context().program();
                    let signature = program
                        .call_signature(&inst)
                        .filter(|sig| !program.parameter_address_is_null(sig))
                        .map(|sig| (sig.first_parameter, sig.parameter_count));
                    let mut at = i;
                    let mut k = 0;
                    while let Some((first, count)) = signature
                        && k < inst.extra_count
                        && k < count
                    {
                        let v = self.function.body().operands
                            [inst.extra_first.wrapping_add(k) as usize];
                        let mut r = SlotAddress {
                            slot: kNoId,
                            offset: 0,
                        };
                        if self.function.context().program().parameters[first as usize + k as usize]
                            .metadata
                            .pass
                            != super::ir_symbol_model_h::PPM_INDIRECT_RESULT
                            || v.is(ValueKind::Slot)
                            || !self.analysis.address_of(v, &mut r)
                            || self.first_field[r.slot as usize] == kNoId
                        {
                            k += 1;
                            continue;
                        }
                        let r#type = self.function.body().slots[r.slot as usize].r#type;
                        let temporary = self.function.body().slots.len() as SlotId;
                        crate::compat::cpp_try!(vector::push(
                            &mut self.function.body_mut().slots,
                            Slot {
                                name: 0,
                                kind: SlotKind::Aggregate,
                                index: 0,
                                reserved: 0,
                                r#type,
                            },
                        ));
                        let mut addr =
                            make_instruction(Opcode::Addr, self.function.body().pointer_type());
                        addr.ops[0] = Value::slot(temporary);
                        addr.location = inst.location;
                        let a_id = crate::compat::cpp_try!(self.emit(
                            block,
                            prev,
                            addr,
                            self.function.body().pointer_type(),
                        ));
                        prev = a_id;
                        let body = self.function.body_mut();
                        let first = body.instructions[i as usize].extra_first;
                        body.operands[first.wrapping_add(k) as usize] =
                            Value::temp(body.instructions[a_id as usize].result);
                        let mut copy =
                            make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
                        copy.ops[0] = Value::temp(body.instructions[a_id as usize].result);
                        copy.ops[1] = v;
                        copy.immediate = storage_bytes(r#type) as i64;
                        copy.location = inst.location;
                        let mut last = at;
                        crate::compat::cpp_try!(self.expand_copy(block, at, &copy, &mut last));
                        at = last;
                        k += 1;
                    }
                    if at != i {
                        prev = at;
                        i = self.function.body().instructions[at as usize].next;
                        continue;
                    }
                } else if inst.op == Opcode::CopyObject || inst.op == Opcode::ZeroInit {
                    let mut x = SlotAddress {
                        slot: kNoId,
                        offset: 0,
                    };
                    let mut y = SlotAddress {
                        slot: kNoId,
                        offset: 0,
                    };
                    let touches = (inst.ops[0].is(ValueKind::Slot)
                        && self.first_field[inst.ops[0].index as usize] != kNoId)
                        || (self.analysis.address_of(inst.ops[0], &mut x)
                            && self.first_field[x.slot as usize] != kNoId)
                        || (inst.op == Opcode::CopyObject
                            && ((inst.ops[1].is(ValueKind::Slot)
                                && self.first_field[inst.ops[1].index as usize] != kNoId)
                                || (self.analysis.address_of(inst.ops[1], &mut y)
                                    && self.first_field[y.slot as usize] != kNoId)));
                    if touches {
                        let mut last = prev;
                        crate::compat::cpp_try!(self.expand_copy(block, prev, &inst, &mut last));
                        unlink_after(self.function.body_mut(), block, last, i);
                        prev = last;
                        i = next;
                        continue;
                    }
                }
                prev = i;
                i = next;
            }
            bi += 1;
        }
        Ok(())
    }
    fn objects_through_slots(&mut self) -> Result<bool, BadAlloc> {
        let whole = |inst: &Instruction| {
            (inst.op == Opcode::Load || inst.op == Opcode::Store)
                && inst.r#type.is_object()
                && inst.flags & IF_VOLATILE.0 == 0
        };
        let mut stored = Vec::new();
        // The initial scans only read the body. The edit scan borrows one
        // instruction at a time beside the slots it grows and the temps it
        // reads; no temp/operand/layout allocation changes during these
        // traversals.
        let body = self.function.body_mut();
        let object_copy = |temps: &[Temp], inst: &Instruction| {
            inst.op == Opcode::CopyObject
                && inst.ops[0].is(ValueKind::Temp)
                && temps[inst.ops[0].index as usize].r#type.is_object()
        };
        let instructions = InstructionWindow::new(body);
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while let Some(inst) = instructions.link(i) {
                if whole(inst) {
                    if stored.is_empty() {
                        crate::compat::cpp_try!(
                            vector::assign(&mut stored, body.temps.len(), 0u8,)
                        );
                    }
                    if inst.op == Opcode::Load && inst.result != kNoId {
                        stored[inst.result as usize] = 1;
                    }
                }
                i = inst.next;
            }
        }
        if stored.is_empty() {
            return Ok(false);
        }
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if !((whole(inst) && inst.op == Opcode::Store) || object_copy(&body.temps, inst)) {
                    crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                        if v.is(ValueKind::Temp) && stored[v.index as usize] == 1 {
                            stored[v.index as usize] = 2;
                        }
                        Ok::<(), BadAlloc>(())
                    }));
                }
                i = body.instructions[i as usize].next;
            }
        }
        let mut rewritten = false;
        let mut copy = |temps: &[Temp], inst: &mut Instruction, from: Value, to: Value| {
            let r#type = if object_copy(temps, inst) {
                temps[inst.ops[0].index as usize].r#type
            } else {
                inst.r#type
            };
            inst.op = Opcode::CopyObject;
            inst.ops[0] = from;
            inst.ops[1] = to;
            inst.immediate = storage_bytes(r#type) as i64;
            inst.sub = r#type.align_log2() as u8;
            inst.r#type = Type::scalar(TypeKind::Void);
            rewritten = true;
        };
        let mut home = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut home, body.temps.len(), kNoId));
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &mut body.instructions[i as usize];
                macro_rules! next_instruction {
                    () => {{
                        i = body.instructions[i as usize].next;
                        continue;
                    }};
                }
                if !whole(inst) && !object_copy(&body.temps, inst) {
                    next_instruction!();
                }
                if inst.op == Opcode::Load {
                    if inst.result == kNoId || stored[inst.result as usize] != 1 {
                        next_instruction!();
                    }
                    let slot = body.slots.len() as u32;
                    crate::compat::cpp_try!(vector::push(
                        &mut body.slots,
                        Slot {
                            name: 0,
                            kind: SlotKind::Aggregate,
                            index: 0,
                            reserved: 0,
                            r#type: inst.r#type,
                        },
                    ));
                    home[inst.result as usize] = slot;
                    inst.result = kNoId;
                    let from = inst.ops[0];
                    copy(&body.temps, inst, from, Value::slot(slot));
                    next_instruction!();
                }
                let value = inst.ops[0];
                if !value.is(ValueKind::Temp) {
                    next_instruction!();
                }
                let to = inst.ops[1];
                if home[value.index as usize] != kNoId {
                    copy(
                        &body.temps,
                        inst,
                        Value::slot(home[value.index as usize]),
                        to,
                    );
                } else if !object_copy(&body.temps, inst)
                    && (value.index < body.parameter_count
                        || body.instructions[body.temps[value.index as usize].def as usize].op
                            == Opcode::Call)
                {
                    let inst = &mut body.instructions[i as usize];
                    copy(&body.temps, inst, value, to);
                }
                i = body.instructions[i as usize].next;
            }
        }
        Ok(rewritten)
    }
    fn scalarize_partial_copies(&mut self) -> Result<bool, BadAlloc> {
        if !self.analysis.partial_copy {
            return Ok(false);
        }
        let mut words = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut words, self.analysis.facts.len(), 0u64));
        let mut any = false;
        for (s, word_entry) in words[..self.analysis.facts.len()].iter_mut().enumerate() {
            if !self.analysis.facts[s].candidate.get() {
                continue;
            }
            for w in &self.analysis.facts[s].wholes {
                if w.0 / 8 < 64 {
                    *word_entry |= 1u64 << (w.0 / 8);
                    any = true;
                }
            }
        }
        if !any {
            return Ok(false);
        }
        let address = |this: &Self, v: Value, a: &mut SlotAddress| {
            if v.is(ValueKind::Slot) {
                *a = SlotAddress {
                    slot: v.index,
                    offset: 0,
                };
                true
            } else {
                this.analysis.address_of(v, a) && this.analysis.address_extent(v) == 0
            }
        };
        let straddles = |this: &Self, v: Value, bytes: u64| {
            let mut a = SlotAddress {
                slot: kNoId,
                offset: 0,
            };
            if !address(this, v, &mut a) || a.offset < 0 || words[a.slot as usize] == 0 {
                return false;
            }
            let first = a.offset as u64;
            let end = first.wrapping_add(bytes);
            (!first.is_multiple_of(8)
                && first / 8 < 64
                && (words[a.slot as usize] >> (first / 8)) & 1 != 0)
                || (!end.is_multiple_of(8)
                    && end / 8 < 64
                    && (words[a.slot as usize] >> (end / 8)) & 1 != 0)
        };
        let mut changed = false;
        // Instruction/field snapshots cross fallible growth, never references.
        // All chunks load before stores.
        for bi in 0..self.function.body().layout.len() {
            let block = self.function.body().layout[bi];
            let mut prev = kNoId;
            let mut i = self.function.body().blocks[block as usize].first;
            while i != kNoId {
                let inst = self.function.body().instructions[i as usize];
                let next = inst.next;
                let bytes = inst.immediate as u64;
                let object = inst.ops[0].is(ValueKind::Temp)
                    && self.function.body().temps[inst.ops[0].index as usize]
                        .r#type
                        .is_object();
                if inst.op != Opcode::CopyObject
                    || inst.flags & IF_VOLATILE.0 != 0
                    || inst.immediate <= 0
                    || bytes > 16
                    || object
                    || (!straddles(self, inst.ops[0], bytes)
                        && !straddles(self, inst.ops[1], bytes))
                {
                    prev = i;
                    i = next;
                    continue;
                }
                #[derive(Clone, Copy)]
                struct Chunk {
                    offset: u64,
                    r#type: Type,
                    value: Value,
                }
                let mut chunks = Vec::new();
                let mut offset = 0u64;
                while offset < bytes {
                    let mut width = 8;
                    while width > bytes.wrapping_sub(offset) {
                        width /= 2;
                    }
                    for side in 0..2 {
                        let mut a = SlotAddress {
                            slot: kNoId,
                            offset: 0,
                        };
                        if address(self, inst.ops[side], &mut a) && a.offset >= 0 {
                            while width > 1
                                && ((a.offset as u64).wrapping_add(offset) % 8).wrapping_add(width)
                                    > 8
                            {
                                width /= 2;
                            }
                        }
                    }
                    let mut load = make_instruction(Opcode::Load, filler_type(width));
                    load.ops[0] = crate::compat::cpp_try!(self.pointer_at(
                        block,
                        &mut prev,
                        inst.ops[0],
                        offset as i64,
                        inst.location
                    ));
                    load.location = inst.location;
                    prev = crate::compat::cpp_try!(self.emit(block, prev, load, load.r#type));
                    crate::compat::cpp_try!(vector::push(
                        &mut chunks,
                        Chunk {
                            offset,
                            r#type: load.r#type,
                            value: Value::temp(
                                self.function.body().instructions[prev as usize].result
                            )
                        }
                    ));
                    offset = offset.wrapping_add(width);
                }
                for chunk in &chunks {
                    let mut store = make_instruction(Opcode::Store, chunk.r#type);
                    store.ops[0] = chunk.value;
                    store.ops[1] = crate::compat::cpp_try!(self.pointer_at(
                        block,
                        &mut prev,
                        inst.ops[1],
                        chunk.offset as i64,
                        inst.location
                    ));
                    store.location = inst.location;
                    prev = crate::compat::cpp_try!(self.emit(
                        block,
                        prev,
                        store,
                        Type::scalar(TypeKind::Void)
                    ));
                }
                unlink_after(self.function.body_mut(), block, prev, i);
                changed = true;
                i = next;
            }
        }
        Ok(changed)
    }
    // Read the tag from its source and copy the private payload on the
    // dispatch edge that needs it, before the case can make any calls.
    fn forward_dispatch_snapshot(
        &mut self,
        block: BlockId,
        dispatch: Instruction,
    ) -> Result<bool, BadAlloc> {
        let body = self.function.body();
        let mut selector = dispatch.ops[0];
        let mut tag = kNoId;
        for _ in 0..4 {
            if !selector.is(ValueKind::Temp) {
                break;
            }
            tag = body.temps[selector.index as usize].def;
            if tag == kNoId || body.instructions[tag as usize].op != Opcode::Convert {
                break;
            }
            selector = body.instructions[tag as usize].ops[0];
        }
        let mut home = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        if tag == kNoId
            || body.instructions[tag as usize].op != Opcode::Load
            || !self
                .analysis
                .address_of(body.instructions[tag as usize].ops[0], &mut home)
            || home.offset != 0
        {
            return Ok(false);
        }
        let facts = &self.analysis.facts[home.slot as usize];
        if !facts.candidate.get()
            || facts.writes.len() != 1
            || facts.reads.len() != 1
            || facts.fields.len() != 1
            || !facts.indexed.is_empty()
            || facts.reads[0].0 == 0
            || facts.reads[0].1 > facts.writes[0].1
        {
            return Ok(false);
        }
        let mut snapshot = kNoId;
        let mut previous = kNoId;
        let mut at = body.blocks[block as usize].first;
        while at != tag && at != body.blocks[block as usize].last {
            let inst = &body.instructions[at as usize];
            if inst.op == Opcode::CopyObject && inst.flags & IF_VOLATILE.0 == 0 {
                previous = snapshot;
                snapshot = at;
            } else if !is_pure(inst)
                && !(inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0)
            {
                previous = kNoId;
                snapshot = kNoId;
            }
            at = inst.next;
        }
        let mut destination = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        if at != tag
            || snapshot == kNoId
            || !self.analysis.address_of(
                body.instructions[snapshot as usize].ops[1],
                &mut destination,
            )
            || destination.slot != home.slot
            || destination.offset != 0
        {
            return Ok(false);
        }
        let mut i = body.instructions[snapshot as usize].next;
        while i != body.blocks[block as usize].last {
            let inst = &body.instructions[i as usize];
            if !is_pure(inst) && !(inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0) {
                return Ok(false);
            }
            i = inst.next;
        }
        let mut source = body.instructions[snapshot as usize].ops[0];
        let mut staged = SlotAddress {
            slot: kNoId,
            offset: 0,
        };
        let mut original = staged;
        if previous != kNoId
            && self.analysis.address_of(source, &mut staged)
            && staged.offset == 0
            && self
                .analysis
                .address_of(body.instructions[previous as usize].ops[1], &mut original)
            && original.slot == staged.slot
            && original.offset == 0
            && body.instructions[previous as usize].immediate
                == body.instructions[snapshot as usize].immediate
        {
            source = body.instructions[previous as usize].ops[0];
        }
        if (!source.is(ValueKind::Temp) || !body.temps[source.index as usize].r#type.is_pointer())
            && !source.is(ValueKind::Slot)
        {
            return Ok(false);
        }
        self.function.ensure_cfg_light()?;
        let cfg = &self.function.context().cfg;
        let edges = cfg.succ.offsets()[block as usize]..cfg.succ.offsets()[block as usize + 1];
        for k in edges {
            let cfg = &self.function.context().cfg;
            let arm = cfg.succ.targets()[k as usize];
            if arm == block
                || cfg.flags[arm as usize] & (BF_HANDLER | BF_EH) != 0
                || cfg.pred_count(arm) != 1
            {
                continue;
            }
            let mut tail = kNoId;
            let mut i = self.function.body().blocks[arm as usize].first;
            while i != self.function.body().blocks[arm as usize].last {
                let payload = self.function.body().instructions[i as usize];
                let mut input = SlotAddress {
                    slot: kNoId,
                    offset: 0,
                };
                let mut output = input;
                if payload.op == Opcode::CopyObject
                    && payload.flags & IF_VOLATILE.0 == 0
                    && self.analysis.address_of(payload.ops[0], &mut input)
                    && input.slot == home.slot
                    && self.analysis.address_extent(payload.ops[0]) == 0
                    && self.analysis.address_of(payload.ops[1], &mut output)
                    && output.slot != home.slot
                    && self.analysis.facts[output.slot as usize].candidate.get()
                {
                    let address =
                        self.pointer_at(arm, &mut tail, source, input.offset, payload.location)?;
                    let body = self.function.body_mut();
                    body.instructions[i as usize].ops[0] = address;
                    body.instructions[i as usize].sub = 0;
                    body.instructions[tag as usize].ops[0] = source;
                    body.instructions[tag as usize].flags &= !IF_TYPED.0;
                    let before = previous_in_block(body, block, snapshot);
                    unlink_after(body, block, before, snapshot);
                    return Ok(true);
                }
                if !is_pure(&payload) {
                    break;
                }
                tail = i;
                i = payload.next;
            }
        }
        Ok(false)
    }

    fn forward_dispatch_snapshots(&mut self) -> Result<bool, BadAlloc> {
        for index in 0..self.function.body().layout.len() {
            let body = self.function.body();
            let block = body.layout[index];
            let terminal = body.blocks[block as usize].last;
            if terminal != kNoId
                && body.instructions[terminal as usize].op == Opcode::Switch
                && self.forward_dispatch_snapshot(block, body.instructions[terminal as usize])?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        // Borrow the body anew between self queries; no enclosing body
        // reference spans mutation or context demand.
        let object_values = self
            .function
            .body()
            .temps
            .iter()
            .any(|temp| temp.r#type.is_object());
        if self.function.body().slots.is_empty() && !object_values {
            return Ok(false);
        }
        let mut rewritten = false;
        if object_values {
            rewritten =
                crate::compat::cpp_try!(canonicalize_object_values(self.function.body_mut()));
            rewritten = return_object_storage(self.function.body_mut()) || rewritten;
            rewritten = crate::compat::cpp_try!(self.objects_through_slots()) || rewritten;
        }
        crate::compat::cpp_try!(
            self.analysis
                .analyze(self.function.context(), self.function.body())
        );
        if self.function.context().level >= 3 && self.forward_dispatch_snapshots()? {
            return Ok(true);
        }
        if crate::compat::cpp_try!(self.scalarize_partial_copies()) {
            rewritten = true;
            crate::compat::cpp_try!(
                self.analysis
                    .analyze(self.function.context(), self.function.body())
            );
        }
        if self.function.context().level >= 3
            && self.function.context().program().target == super::target_model_h::Target::Linux
        {
            // A whole argument staged for a slot that cannot be split
            // (often indexed dynamically) should reach copy coalescing
            // intact. Filler words would make it spill one register per
            // word and hide the original argument.
            for copy in &self.analysis.copies {
                let dest = &self.analysis.facts[copy.to.slot as usize];
                let from = &self.analysis.facts[copy.from.slot as usize];
                if from.parameter_copy
                    && !dest.candidate.get()
                    && from.fields.is_empty()
                    && from.candidate.get()
                    && copy.bytes > 16
                    && copy.from.offset == 0
                    && copy.to.offset == 0
                    && from.reads.len() == 1
                    && copy.bytes
                        == storage_bytes(self.function.body().slots[copy.from.slot as usize].r#type)
                    && copy.bytes
                        == storage_bytes(self.function.body().slots[copy.to.slot as usize].r#type)
                    && from.writes.len() == 1
                    && from.writes[0] == (0, copy.bytes)
                    && !from.call_written
                {
                    from.candidate.set(false);
                }
            }
        }
        crate::compat::cpp_try!(self.mark_recurrent_fields());
        crate::compat::cpp_try!(vector::assign(
            &mut self.first_field,
            self.function.body().slots.len(),
            kNoId
        ));
        let mut any = false;
        let slots = self.function.body().slots.len() as u32;
        let mut settled = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut settled, slots as usize, 0u8));
        // Settling only edits scratch facts. Walk the paired original slot
        // and decision columns while the source slot table is loaned.
        let slot_table = &self.function.body().slots[..slots as usize];
        for (si, (slot, decision)) in slot_table.iter().zip(&mut settled).enumerate() {
            let r#type = slot.r#type;
            if self.analysis.facts[si].call_written && self.analysis.facts[si].copied_out {
                continue;
            }
            let facts = &mut self.analysis.facts[si];
            let filled = facts.fills != 0
                && facts.spans.len() == facts.fills as usize
                && facts.stores.is_empty()
                && facts.indexed.is_empty()
                && !facts.read_apart;
            if facts.candidate.get() && filled {
                crate::compat::cpp_try!(vector::assign_copy(&mut facts.direct, &facts.fields));
                distinct(&mut facts.direct);
            } else {
                facts.fills = 0;
            }
            if !facts.candidate.get()
                || !crate::compat::cpp_try!(self.analysis.settle(storage_bytes(r#type), si as u32))
            {
                continue;
            }
            *decision = 1;
            let facts = &mut self.analysis.facts[si];
            if (r#type.is_object() || facts.forced != 0) && !facts.partial {
                facts.packed = Self::packable(facts, storage_bytes(r#type));
            }
        }
        self.agree_packing(&settled);
        // settled has one entry per slot (assigned above), walked in slot order.
        for (si, &done) in settled.iter().enumerate() {
            if done == 0 {
                continue;
            }
            let facts = &mut self.analysis.facts[si];
            if facts.forced & !facts.packed != 0 {
                continue;
            }
            crate::compat::cpp_try!(Self::pack(facts));
            let whole = self.function.body().slots[si].kind == SlotKind::Field
                && !facts.zeroed
                && facts.spans.is_empty()
                && facts.indexed.is_empty()
                && facts.fields.len() == 1
                && facts.fields[0].offset == 0
                && facts.fields[0].r#type == self.function.body().slots[si].r#type;
            if whole || self.in_place(&self.analysis.facts[si]) {
                continue;
            }
            self.first_field[si] = self.function.body().slots.len() as u32;
            for f in &self.analysis.facts[si].fields {
                crate::compat::cpp_try!(vector::push(
                    &mut self.function.body_mut().slots,
                    Slot {
                        name: 0,
                        kind: SlotKind::Field,
                        index: 0,
                        reserved: 0,
                        r#type: f.r#type
                    }
                ));
            }
            any = true;
        }
        if !any || !self.compatible_copies() {
            return Ok(rewritten);
        }
        crate::compat::cpp_try!(self.rewrite());
        Ok(true)
    }
    fn compatible_copies(&mut self) -> bool {
        // Float sharing only edits slot types and the separate fact column.
        // The layout and instruction links stay borrowed across those edits.
        let body = self.function.body_mut();
        let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
        let mut changed = true;
        while changed {
            changed = false;
            for &block in &body.layout {
                let mut i = body.blocks[block as usize].first;
                loop {
                    let Some(inst) = instructions.get(i as usize) else {
                        assert!(i == kNoId, "invalid instruction link");
                        break;
                    };
                    macro_rules! next_instruction {
                        () => {{
                            i = inst.next;
                            continue;
                        }};
                    }
                    if inst.op != Opcode::CopyObject {
                        next_instruction!();
                    }
                    let mut x = SlotAddress {
                        slot: kNoId,
                        offset: 0,
                    };
                    let mut y = SlotAddress {
                        slot: kNoId,
                        offset: 0,
                    };
                    if inst.ops[0].is(ValueKind::Slot) {
                        x = SlotAddress {
                            slot: inst.ops[0].index,
                            offset: 0,
                        };
                    } else if !self.analysis.address_of(inst.ops[0], &mut x) {
                        next_instruction!();
                    }
                    if inst.ops[1].is(ValueKind::Slot) {
                        y = SlotAddress {
                            slot: inst.ops[1].index,
                            offset: 0,
                        };
                    } else if !self.analysis.address_of(inst.ops[1], &mut y) {
                        next_instruction!();
                    }
                    if self.first_field[x.slot as usize] == kNoId
                        || self.first_field[y.slot as usize] == kNoId
                    {
                        next_instruction!();
                    }
                    changed = Self::share_floats(
                        &mut self.analysis.facts,
                        &self.first_field,
                        &mut body.slots,
                        &x,
                        &y,
                        inst.immediate as u64,
                    ) || changed;
                    if x.slot == y.slot
                        || !Self::same_fields(&self.analysis.facts, &x, &y, inst.immediate as u64)
                    {
                        self.first_field[y.slot as usize] = kNoId;
                        self.first_field[x.slot as usize] = kNoId;
                        changed = true;
                    }
                    i = inst.next;
                }
            }
        }
        for s in 0..self.first_field.len() {
            if self.first_field[s] != kNoId {
                return true;
            }
        }
        false
    }
    fn share_floats(
        facts: &mut [SlotFacts],
        first_field: &[u32],
        slots: &mut [Slot],
        x: &SlotAddress,
        y: &SlotAddress,
        bytes: u64,
    ) -> bool {
        let mut changed = false;
        // Index the two original vector identities separately: they may alias.
        // All type demands stay live after each earlier field write.
        for i in 0..facts[x.slot as usize].fields.len() {
            if facts[x.slot as usize].fields[i].offset < x.offset as u64
                || facts[x.slot as usize].fields[i]
                    .offset
                    .wrapping_add(storage_bytes(facts[x.slot as usize].fields[i].r#type))
                    > (x.offset as u64).wrapping_add(bytes)
            {
                continue;
            }
            let at = facts[x.slot as usize].fields[i]
                .offset
                .wrapping_sub(x.offset as u64)
                .wrapping_add(y.offset as u64);
            for k in 0..facts[y.slot as usize].fields.len() {
                if facts[y.slot as usize].fields[k].offset == at
                    && float_twins(
                        facts[x.slot as usize].fields[i].r#type,
                        facts[y.slot as usize].fields[k].r#type,
                    )
                {
                    let integer = if facts[x.slot as usize].fields[i].r#type.is_float() {
                        (y.slot as usize, k)
                    } else {
                        (x.slot as usize, i)
                    };
                    let floating = if facts[x.slot as usize].fields[i].r#type.is_float() {
                        facts[x.slot as usize].fields[i].r#type
                    } else {
                        facts[y.slot as usize].fields[k].r#type
                    };
                    let field = first_field[if facts[x.slot as usize].fields[i].r#type.is_float() {
                        y.slot as usize
                    } else {
                        x.slot as usize
                    }]
                    .wrapping_add(
                        if facts[x.slot as usize].fields[i].r#type.is_float() {
                            k as u32
                        } else {
                            i as u32
                        },
                    );
                    facts[integer.0].fields[integer.1].r#type = floating;
                    slots[field as usize].r#type = floating;
                    changed = true;
                }
            }
        }
        changed
    }
    fn same_fields(facts: &[SlotFacts], x: &SlotAddress, y: &SlotAddress, bytes: u64) -> bool {
        let in_span = |a: &SlotAddress, f: &Field| {
            f.offset >= a.offset as u64
                && f.offset.wrapping_add(storage_bytes(f.r#type))
                    <= (a.offset as u64).wrapping_add(bytes)
        };
        let mut count_x = 0u32;
        let mut count_y = 0u32;
        for f in &facts[x.slot as usize].fields {
            count_x = count_x.wrapping_add(u32::from(in_span(x, f)));
        }
        for f in &facts[y.slot as usize].fields {
            if !in_span(y, f) {
                continue;
            }
            count_y = count_y.wrapping_add(1);
            let at = f
                .offset
                .wrapping_sub(y.offset as u64)
                .wrapping_add(x.offset as u64);
            let mut found = false;
            for g in &facts[x.slot as usize].fields {
                found = found
                    || (g.offset == at
                        && (g.r#type == f.r#type || integer_twins(g.r#type, f.r#type)));
            }
            if !found {
                return false;
            }
        }
        count_x == count_y
    }
}

// Return the slot directly when its whole-object load immediately precedes
// the return, avoiding a separate home for the loaded object.
fn return_object_storage(body: &mut FunctionBody) -> bool {
    let mut changed = false;
    for position in 0..body.layout.len() {
        let block = body.layout[position];
        let last = body.blocks[block as usize].last;
        if last == kNoId {
            continue;
        }
        let ret = body.instructions[last as usize];
        if ret.op != Opcode::Return || !ret.r#type.is_object() || !ret.ops[0].is(ValueKind::Temp) {
            continue;
        }
        let prev = previous_in_block(body, block, last);
        if prev == kNoId || body.instructions[prev as usize].result != ret.ops[0].index {
            continue;
        }
        let load = body.instructions[prev as usize];
        if load.op != Opcode::Load || load.r#type != ret.r#type || load.flags & IF_VOLATILE.0 != 0 {
            continue;
        }
        let mut storage = load.ops[0];
        if storage.is(ValueKind::Temp) && storage.index >= body.parameter_count {
            let def = body.temps[storage.index as usize].def;
            if def != kNoId && body.instructions[def as usize].op == Opcode::Addr {
                storage = body.instructions[def as usize].ops[0];
            }
        }
        if !storage.is(ValueKind::Slot) || body.slots[storage.index as usize].r#type != ret.r#type {
            continue;
        }
        body.instructions[last as usize].ops[0] = storage;
        let before_load = previous_in_block(body, block, prev);
        unlink_after(body, block, before_load, prev);
        changed = true;
    }
    changed
}

pub static SPLIT_AGGREGATE_SLOTS: PassFunction = PassFunction {
    run: split_aggregate_slots,
};
pub fn split_aggregate_slots(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = AggregateSlots::new(context);
    pass.run()
}
