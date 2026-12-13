//! Translation of dev/src/opt/static_init.cpp.
use super::function_ir_h::*;
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::*;
use super::lowir_literals_cpp::integer_as_float;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::scalar_fold_h::*;
use crate::compat::{BadAlloc, stable_sort, vector};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum KnownKind {
    Unknown,
    Literal,
    Address,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Known {
    kind: KnownKind,
    c: Constant,
    symbol: SymbolId,
    offset: i64,
}

// Known() value-initializes all fields, including the inactive payload.
const ZERO_KNOWN: Known = Known {
    kind: KnownKind::Unknown,
    c: Constant {
        kind: ValueKind(0),
        float_kind: TypeKind(0),
        bits: Literal { low: 0, high: 0 },
    },
    symbol: 0,
    offset: 0,
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Stored {
    symbol: SymbolId,
    offset: i64,
    r#type: Type,
    value: Known,
    inst: InstId,
    epoch: u32,
}

const K_MAX_ITEMS: u32 = 4096;

struct StaticInit<'a> {
    program: &'a mut Program,
    function: SymbolId,
    detail: usize,
    temps: Vec<Known>,
    stores: Vec<Stored>,
    epoch: u32,
}

impl<'a> StaticInit<'a> {
    fn new(program: &'a mut Program, function: SymbolId, detail: usize) -> Self {
        Self {
            program,
            function,
            detail,
            temps: Vec::new(),
            stores: Vec::new(),
            epoch: 0,
        }
    }

    fn body(&self) -> &FunctionBody {
        self.program.functions[self.detail]
            .body
            .get()
            .expect("initialization body")
    }

    fn candidate(&self, s: SymbolId) -> bool {
        let symbol = &self.program.symbols[s as usize];
        if symbol.kind != SymbolKind::GlobalDefinition
            || symbol.metadata.facts.binding != SBM_INTERNAL
            || symbol.metadata.facts.storage != GSM_DEFAULT
            || symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0
            || symbol.metadata.section != 0
        {
            return false;
        }
        let g = &self.program.globals[symbol.detail as usize];
        if g.init == GlobalInit::Zero {
            return g.typed;
        }
        if g.init != GlobalInit::Data || g.item_count > K_MAX_ITEMS {
            return false;
        }
        for k in 0..g.item_count {
            if self.program.data_items[g.first_item.wrapping_add(k) as usize].kind
                != DataItemKind::Zero
            {
                return false;
            }
        }
        true
    }

    // The source's member function, with the program passed apart so that
    // convert can call it beside the borrowed stores.
    fn span(program: &Program, g: &Global) -> u64 {
        if g.typed {
            return storage_bytes(g.r#type);
        }
        let mut bytes = 0u64;
        for k in 0..g.item_count {
            bytes = bytes.wrapping_add(
                program.data_items[g.first_item.wrapping_add(k) as usize].amount as u64,
            );
        }
        bytes
    }

    fn value(&self, v: Value) -> Known {
        let mut k = ZERO_KNOWN;
        if literal_constant(self.body(), v, &mut k.c) {
            k.kind = KnownKind::Literal;
        } else if v.is(ValueKind::Symbol) {
            k.kind = KnownKind::Address;
            k.symbol = v.index;
            k.offset = 0;
        } else if v.is(ValueKind::Temp) && (v.index as usize) < self.temps.len() {
            k = self.temps[v.index as usize];
        }
        k
    }

    fn load(&self, inst: &Instruction) -> Result<Known, BadAlloc> {
        let mut out = ZERO_KNOWN;
        let at = self.value(inst.ops[0]);
        if inst.flags & IF_VOLATILE.0 != 0 || at.kind != KnownKind::Address {
            return Ok(out);
        }
        let size = storage_bytes(inst.r#type);
        for s in self.stores.iter().rev() {
            let bytes = storage_bytes(s.r#type);
            if s.symbol != at.symbol
                || s.offset.wrapping_add(bytes as i64) <= at.offset
                || at.offset.wrapping_add(size as i64) <= s.offset
            {
                continue;
            }
            if s.epoch == self.epoch && s.offset == at.offset && s.r#type == inst.r#type {
                out = s.value;
            }
            return Ok(out);
        }
        let program: &Program = self.program;
        if inst.r#type.is_pointer() {
            let mut target = kNoId;
            let mut addend = 0;
            if read_readonly_address(
                program,
                at.symbol,
                at.offset,
                None,
                &mut target,
                Some(&mut addend),
            )? {
                out.kind = KnownKind::Address;
                out.symbol = target;
                out.offset = addend;
            }
        } else if read_readonly_scalar(
            program,
            at.symbol,
            at.offset,
            inst.r#type,
            &mut out.c,
            None,
        )? {
            out.kind = KnownKind::Literal;
        }
        Ok(out)
    }

    fn fold(&self, inst: &Instruction) -> Result<Known, BadAlloc> {
        let mut out = ZERO_KNOWN;
        let a = self.value(inst.ops[0]);
        match inst.op {
            Opcode::Addr => {
                if a.kind == KnownKind::Address {
                    out = a;
                }
                return Ok(out);
            }
            Opcode::Index => {
                let b = self.value(inst.ops[1]);
                if a.kind == KnownKind::Address
                    && b.kind == KnownKind::Literal
                    && b.c.kind == ValueKind::Integer
                {
                    out = a;
                    out.offset = out.offset.wrapping_add(
                        (b.c.bits.low as i64).wrapping_mul(storage_bytes(inst.r#type) as i64),
                    );
                }
                return Ok(out);
            }
            Opcode::Copy => {
                if a.kind == KnownKind::Address && inst.r#type.is_pointer() {
                    out = a;
                } else if a.kind == KnownKind::Literal && fold_copy(inst.r#type, &a.c, &mut out.c) {
                    out.kind = KnownKind::Literal;
                }
                return Ok(out);
            }
            Opcode::Load => return self.load(inst),
            _ => {}
        }
        if a.kind != KnownKind::Literal {
            return Ok(out);
        }
        let b = self.value(inst.ops[1]);
        let mut folded = false;
        if inst.op == Opcode::Unary {
            folded = fold_unary(UnaryOp(inst.sub), inst.r#type, &a.c, &mut out.c);
        } else if inst.op == Opcode::Convert {
            folded = crate::compat::cpp_try!(fold_convert(
                ConvertOp(inst.sub),
                inst.r#type,
                convert_source_type(inst),
                &a.c,
                &mut out.c,
            ));
        } else if inst.op == Opcode::Binary && b.kind == KnownKind::Literal {
            folded = crate::compat::cpp_try!(fold_binary(
                BinaryOp(inst.sub),
                inst.r#type,
                &a.c,
                &b.c,
                &mut out.c
            ));
        } else if inst.op == Opcode::Compare && b.kind == KnownKind::Literal {
            folded = crate::compat::cpp_try!(fold_compare(
                ComparePredicate(inst.sub),
                inst.r#type,
                &a.c,
                &b.c,
                &mut out.c,
            ));
        }
        if folded {
            out.kind = KnownKind::Literal;
        }
        Ok(out)
    }

    fn storable(&self, r#type: Type, v: &mut Known) -> Result<bool, BadAlloc> {
        let kind = r#type.kind();
        if v.kind == KnownKind::Address {
            return Ok(r#type.is_pointer());
        }
        if v.kind != KnownKind::Literal {
            return Ok(false);
        }
        if kind == TypeKind::F32 || kind == TypeKind::F64 {
            if v.c.kind == ValueKind::Integer {
                v.c.bits = crate::compat::cpp_try!(integer_as_float(kind, &v.c.bits, false));
                v.c.kind = ValueKind::Float;
                v.c.float_kind = kind;
            }
            return Ok(v.c.kind == ValueKind::Float && v.c.float_kind == kind);
        }
        if v.c.kind != ValueKind::Integer
            || !(r#type.is_integer() || r#type.is_pointer())
            || kind == TypeKind::I1
            || kind == TypeKind::I128
        {
            return Ok(false);
        }
        v.c.bits = normalize_integer(r#type, v.c.bits);
        Ok(true)
    }

    fn store(&mut self, id: InstId, inst: &Instruction) -> Result<(), BadAlloc> {
        let at = self.value(inst.ops[1]);
        if at.kind != KnownKind::Address {
            self.epoch = self.epoch.wrapping_add(1);
            return Ok(());
        }
        let mut v = self.value(inst.ops[0]);
        if inst.flags & IF_VOLATILE.0 == 0
            && self.candidate(at.symbol)
            && crate::compat::cpp_try!(self.storable(inst.r#type, &mut v))
        {
            crate::compat::cpp_try!(vector::push(
                &mut self.stores,
                Stored {
                    symbol: at.symbol,
                    offset: at.offset,
                    r#type: inst.r#type,
                    value: v,
                    inst: id,
                    epoch: self.epoch,
                },
            ));
        } else {
            let mut unknown = Stored {
                symbol: at.symbol,
                offset: at.offset,
                r#type: inst.r#type,
                value: ZERO_KNOWN,
                inst: kNoId,
                epoch: self.epoch,
            };
            unknown.value.kind = KnownKind::Unknown;
            crate::compat::cpp_try!(vector::push(&mut self.stores, unknown));
        }
        Ok(())
    }

    // The source's member function, with the program passed apart so that
    // the stores it reads stay borrowed beside it.
    fn convert(program: &mut Program, s: SymbolId, mine: &mut [&Stored]) -> Result<bool, BadAlloc> {
        let detail = program.symbols[s as usize].detail as usize;
        let bytes = Self::span(program, &program.globals[detail]);
        let g = &mut program.globals[detail];
        stable_sort::stable_sort(mine, |a, b| a.offset < b.offset);
        let mut last: Vec<&Stored> = Vec::new();
        for &st in mine.iter() {
            let size = storage_bytes(st.r#type);
            let align = if size >= 16 { 16 } else { size };
            if st.inst == kNoId
                || st.offset < 0
                || size == 0
                || !(st.offset as u64).is_multiple_of(align)
                || (st.offset as u64).wrapping_add(size) > bytes
            {
                return Ok(false);
            }
            if !last.is_empty()
                && last[last.len() - 1].offset == st.offset
                && storage_bytes(last[last.len() - 1].r#type) == size
            {
                let end = last.len() - 1;
                last[end] = st;
            } else if !last.is_empty()
                && (last[last.len() - 1].offset as u64)
                    .wrapping_add(storage_bytes(last[last.len() - 1].r#type))
                    > st.offset as u64
            {
                return Ok(false);
            } else {
                crate::compat::cpp_try!(vector::push(&mut last, st));
            }
        }
        let zero_value = |st: &Stored| {
            st.value.kind == KnownKind::Literal
                && st.value.c.bits.low == 0
                && st.value.c.bits.high == 0
        };
        if !g.typed || g.r#type.is_object() {
            let first = program.data_items.len() as u32;
            let mut at = 0u64;
            // Explicit mutable parameters are the C++ lambda's captures;
            // each call ends the borrow before the next data-item append.
            let zero = |to: u64, at: &mut u64, data_items: &mut Vec<DataItem>| {
                if to <= *at {
                    return Ok(());
                }
                let item = DataItem {
                    kind: DataItemKind::Zero,
                    r#type: Type::scalar(TypeKind::Void),
                    constant: ZERO_KNOWN.c,
                    address: kNoId,
                    amount: to.wrapping_sub(*at) as i64,
                };
                crate::compat::cpp_try!(vector::push(data_items, item));
                *at = to;
                Ok::<(), BadAlloc>(())
            };
            for &st in &last {
                if zero_value(st) {
                    continue;
                }
                crate::compat::cpp_try!(zero(st.offset as u64, &mut at, &mut program.data_items,));
                let mut item = DataItem {
                    kind: DataItemKind(0),
                    r#type: st.r#type,
                    constant: ZERO_KNOWN.c,
                    address: kNoId,
                    amount: 0,
                };
                if st.value.kind == KnownKind::Address {
                    item.kind = DataItemKind::Address;
                    item.address = st.value.symbol;
                    item.amount = st.value.offset;
                } else {
                    item.kind = DataItemKind::Scalar;
                    item.constant = st.value.c;
                }
                crate::compat::cpp_try!(vector::push(&mut program.data_items, item,));
                at = at.wrapping_add(storage_bytes(st.r#type));
            }
            crate::compat::cpp_try!(zero(bytes, &mut at, &mut program.data_items,));
            g.init = GlobalInit::Data;
            g.first_item = first;
            g.item_count = (program.data_items.len() as u32).wrapping_sub(first);
            return Ok(true);
        }
        if last.len() != 1
            || last[0].offset != 0
            || storage_bytes(last[0].r#type) != bytes
            || (last[0].r#type != g.r#type
                && !(last[0].r#type.is_pointer() && g.r#type.is_pointer()))
        {
            return Ok(false);
        }
        let st = last[0];
        if zero_value(st) {
            return Ok(true);
        }
        if st.value.kind == KnownKind::Address {
            g.init = GlobalInit::Address;
            g.address = st.value.symbol;
            g.addend = st.value.offset;
        } else {
            g.init = GlobalInit::Constant;
            g.constant = st.value.c;
        }
        Ok(true)
    }

    fn run(
        &mut self,
        unwritten: &mut Vec<u8>,
        mut moved: Option<&mut Vec<u8>>,
    ) -> Result<bool, BadAlloc> {
        // Instruction queries are scalar snapshots, so borrowing self for
        // store or fold retains no element reference. No IR storage grows
        // here. find_unwritten_globals reads the bodies through the program.
        // The selected body is reborrowed exclusively only for the final edits.
        if self.body().layout.is_empty() {
            return Ok(false);
        }
        let temps = self.body().temps.len();
        crate::compat::cpp_try!(vector::assign(&mut self.temps, temps, ZERO_KNOWN));
        let entry = self.body().layout[0];
        let mut i = self.body().blocks[entry as usize].first;
        while i != kNoId {
            let inst = self.body().instructions[i as usize];
            if inst.op == Opcode::Store {
                crate::compat::cpp_try!(self.store(i, &inst));
            } else if may_write_memory(self.program, &inst) {
                self.epoch = self.epoch.wrapping_add(1);
            }
            if inst.result != kNoId && (inst.result as usize) < self.temps.len() {
                self.temps[inst.result as usize] = crate::compat::cpp_try!(self.fold(&inst));
            }
            i = self.body().instructions[i as usize].next;
        }
        if self.stores.is_empty() {
            return Ok(false);
        }
        let mut skip = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut skip,
            self.body().instructions.len(),
            0u8,
        ));
        let mut bad = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut bad, self.program.symbols.len(), 0u8,));
        for st in &self.stores {
            if st.inst == kNoId {
                bad[st.symbol as usize] = 1;
            } else {
                skip[st.inst as usize] = 1;
            }
        }
        crate::compat::cpp_try!(find_unwritten_globals(
            self.program,
            unwritten,
            self.function,
            Some(&skip),
        ));
        for st in &self.stores {
            if st.inst != kNoId && st.value.kind == KnownKind::Address {
                unwritten[st.value.symbol as usize] = 0;
            }
        }
        // The stores are complete: order and mine borrow them, beside the
        // program that convert edits.
        let stores = &self.stores;
        let mut order: Vec<&Stored> = Vec::new();
        for st in stores {
            if bad[st.symbol as usize] == 0 && unwritten[st.symbol as usize] != 0 {
                crate::compat::cpp_try!(vector::push(&mut order, st));
            }
        }
        stable_sort::stable_sort(&mut order, |a, b| a.symbol < b.symbol);
        let mut mine = Vec::new();
        let mut removed = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut removed,
            self.body().instructions.len(),
            0u8,
        ));
        let mut changed = false;
        let mut k = 0;
        while k < order.len() {
            let mut end = k;
            while end < order.len() && order[end].symbol == order[k].symbol {
                end += 1;
            }
            crate::compat::cpp_try!(vector::assign_copy(&mut mine, &order[k..end]));
            let symbol = order[k].symbol;
            k = end;
            if mine.len() > K_MAX_ITEMS as usize
                || !crate::compat::cpp_try!(Self::convert(self.program, symbol, &mut mine))
            {
                unwritten[symbol as usize] = 0;
                continue;
            }
            for &m in &mine {
                removed[m.inst as usize] = 1;
            }
            if let Some(moved) = moved.as_deref_mut() {
                moved[symbol as usize] = 1;
            }
            changed = true;
        }
        if !changed {
            return Ok(false);
        }
        let body = self.program.functions[self.detail]
            .body
            .get_mut()
            .expect("initialization body");
        let mut prev = kNoId;
        let mut i = body.blocks[entry as usize].first;
        while i != kNoId {
            let next = body.instructions[i as usize].next;
            if removed[i as usize] != 0 {
                unlink_after(body, entry, prev, i);
            } else {
                prev = i;
            }
            i = next;
        }
        Ok(true)
    }
}

impl Drop for StaticInit<'_> {
    fn drop(&mut self) {
        // C++ member destruction is the reverse of declaration order.
        drop(std::mem::take(&mut self.stores));
        drop(std::mem::take(&mut self.temps));
    }
}

pub fn initialize_statically(
    program: &mut Program,
    unwritten: &mut Vec<u8>,
    mut moved: Option<&mut Vec<u8>>,
) -> Result<bool, BadAlloc> {
    if let Some(moved) = moved.as_deref_mut() {
        crate::compat::cpp_try!(vector::assign(moved, program.symbols.len(), 0u8));
    }
    let mut changed = false;
    let mut s = 0u32;
    while (s as usize) < program.symbols.len() {
        let symbol = &program.symbols[s as usize];
        if symbol.kind == SymbolKind::FunctionDefinition
            && symbol.metadata.facts.role == SR_INIT
            && !program.functions[symbol.detail as usize].body.is_null()
        {
            let detail = symbol.detail as usize;
            let mut pass = StaticInit::new(program, s, detail);
            changed = crate::compat::cpp_try!(pass.run(unwritten, moved));
            break;
        }
        s = s.wrapping_add(1);
    }
    if unwritten.len() != program.symbols.len() {
        crate::compat::cpp_try!(find_unwritten_globals(program, unwritten, kNoId, None));
    }
    Ok(changed)
}
