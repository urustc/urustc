//! Translation of dev/src/lower/c_initializer_data.cpp.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{BracedInitList, Expr};
use super::c_initializer_h::*;
use super::c_initializer_intervals_h::{CArrayRectangle, WinningInitializerRectangles};
use super::constant_c_array_h::{CArrayConstant, VisitCArrayPatches};
use super::constant_interpreter_h::ConstantInterpreter;
use super::constant_lowering_cpp::DataItemBytes;
use super::constant_values_h::{ConstValue, ConstValueDraft, RootKind, ValueKind};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{DataMember, VariableEntity};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::{Constant, Literal};
use super::lowir_program_h::DataItem;
use super::lowir_types_h::{
    DataItemKind, Type as IrType, TypeKind as IrKind, ValueKind as IrValueKind,
};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{
    ProgramLowering, StaticData, StaticPlacement, StaticValue, StaticValueKind, UnitLowering,
};
use super::semantic_types_h::{Type, TypeKind};
use super::small_list_h::SmallList;
use super::string_literals_h::{ReadStringCodeUnits, StringCodeUnits};
use super::symbol_lowering_cpp::SymbolFailure;
use super::token_kind_h::TokenKind;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node};
use crate::compat::{
    BadAlloc, CppDefault, deque::Deque, ordered_map::OrderedMap, sequence, sort::sort, vector,
};
use crate::compat::{nullable_owned::NullableOwned, owned::Owned};
use std::cell::RefCell;
use std::ffi::c_void;
use std::{mem::MaybeUninit, ptr};

const NO_INDEX: usize = usize::MAX;

fn zero_data_item() -> DataItem {
    DataItem {
        kind: DataItemKind::Scalar,
        r#type: IrType::scalar(IrKind::Void),
        constant: Constant {
            kind: IrValueKind::None,
            float_kind: IrKind::Void,
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        amount: 0,
    }
}

fn IsZeroItem(item: &DataItem) -> bool {
    item.kind == DataItemKind::Zero
        || (item.kind == DataItemKind::Scalar
            && item.constant.bits.low == 0
            && item.constant.bits.high == 0)
}

type Placements = Vec<StaticPlacement>;

fn CollectPlacements(
    data: &StaticData,
    first: u64,
    size: u64,
    pointer_bytes: u8,
    out: &mut Placements,
) -> Result<bool, BadAlloc> {
    let mut offset = 0;
    for item in &data.items {
        let mut alignment = 0;
        let width = DataItemBytes(item, &mut alignment, pointer_bytes);
        if width > size - offset {
            return Ok(false);
        }
        if !IsZeroItem(item) {
            vector::push(
                out,
                StaticPlacement {
                    offset: first.wrapping_add(offset),
                    size: width,
                    item: *item,
                },
            )?;
        }
        offset += width;
    }
    Ok(offset == size)
}

fn BytePlacement(offset: u64, value: u8) -> StaticPlacement {
    StaticPlacement {
        offset,
        size: 1,
        item: DataItem {
            kind: DataItemKind::Scalar,
            r#type: IrType::scalar(IrKind::U8),
            constant: Constant {
                kind: IrValueKind::Integer,
                float_kind: IrKind::Void,
                bits: integer_literal(i64::from(value)),
            },
            address: 0,
            amount: 0,
        },
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ByteWrite {
    offset: u64,
    mask: u8,
    value: u8,
}

impl CppDefault for ByteWrite {
    fn cpp_default() -> MaybeUninit<Self> {
        MaybeUninit::uninit()
    }
}

#[repr(C)]
struct FieldData {
    first: u64,
    limit: u64,
    // Rust drops fields in declaration order.
    bits: SmallList<ByteWrite, 4>,
    items: Placements,
    repeated: usize,
    stride: u64,
    bit_first: u64,
    bit_limit: u64,
}

impl Default for FieldData {
    fn default() -> Self {
        Self {
            first: 0,
            limit: 0,
            items: Vec::new(),
            bits: SmallList::new(),
            repeated: NO_INDEX,
            stride: 0,
            bit_first: 0,
            bit_limit: 0,
        }
    }
}

impl FieldData {
    fn has_items(&self, cells: Option<&Deque<Placements>>) -> bool {
        !self.items.is_empty()
            || (self.repeated != NO_INDEX && !cells.must().at(self.repeated).is_empty())
    }

    fn has_data(&self, cells: Option<&Deque<Placements>>) -> bool {
        self.has_items(cells) || self.bits.iter().any(|byte| byte.value != 0)
    }

    fn append(
        &self,
        cells: Option<&Deque<Placements>>,
        output: &mut Placements,
    ) -> Result<(), BadAlloc> {
        sequence::insert(output, &self.items)?;
        if self.repeated != NO_INDEX {
            let repeated = cells.must().at(self.repeated);
            let mut offset = self.first;
            while offset < self.limit {
                for mut placement in repeated.iter().copied() {
                    placement.offset = placement.offset.wrapping_add(offset);
                    vector::push(output, placement)?;
                }
                offset = offset.wrapping_add(self.stride);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Default)]
struct MaskedByte {
    mask: u8,
    value: u8,
}

// Active replacement ranges suppress nonzero pieces of the base. Keep the
// nonzero replacements indexed separately from zero writes.
#[derive(Default)]
struct ActiveRecordData {
    nonzero_bits_: OrderedMap<u64, ()>,
    bits_: OrderedMap<u64, MaskedByte>,
    nonzero_fields_: OrderedMap<u64, usize>,
    fields_: OrderedMap<u64, usize>,
}

impl ActiveRecordData {
    fn change(
        &mut self,
        fields: &Deque<FieldData>,
        cells: Option<&Deque<Placements>>,
        field: usize,
        enter: bool,
    ) -> Result<(), BadAlloc> {
        let data = fields.at(field);
        for &byte in data.bits.iter() {
            self.change_bits(byte, enter)?;
        }
        let first = data.first;
        if first < data.limit {
            if enter {
                *self.fields_.subscript_default(first)? = field;
                if data.has_items(cells) {
                    *self.nonzero_fields_.subscript_default(first)? = field;
                }
            } else {
                self.fields_.erase_key(&first);
                self.nonzero_fields_.erase_key(&first);
            }
        }
        Ok(())
    }

    fn render(
        &self,
        fields: &Deque<FieldData>,
        cells: Option<&Deque<Placements>>,
        base: &Placements,
        output: &mut Placements,
    ) -> Result<bool, BadAlloc> {
        output.clear();
        if !self.keep_base(fields, base, output)? {
            return Ok(false);
        }
        self.nonzero_fields_
            .try_for_each_entry(|_, &field| fields.at(field).append(cells, output))?;
        self.nonzero_bits_.try_for_each_key(|&offset| {
            let next = Self::after(base, offset);
            if next == 0 || base[next - 1].offset.wrapping_add(base[next - 1].size) <= offset {
                vector::push(
                    output,
                    BytePlacement(offset, self.bits_.find(&offset).must().value),
                )?;
            }
            Ok::<(), BadAlloc>(())
        })?;
        sort(output, |a, b| a.offset < b.offset);
        Ok(true)
    }

    fn after(base: &Placements, offset: u64) -> usize {
        base.partition_point(|entry| entry.offset <= offset)
    }

    fn change_bits(&mut self, source: ByteWrite, enter: bool) -> Result<(), BadAlloc> {
        let byte = self.bits_.subscript_default(source.offset)?;
        if enter {
            byte.mask |= source.mask;
            byte.value |= source.value;
        } else {
            byte.mask &= !source.mask;
            byte.value &= !source.mask;
        }
        if byte.value != 0 {
            self.nonzero_bits_.insert_set_copy::<_, BadAlloc>(
                &source.offset,
                || Ok(source.offset),
                false,
            )?;
        } else {
            self.nonzero_bits_.erase_key(&source.offset);
        }
        if byte.mask == 0 {
            self.bits_.erase_key(&source.offset);
        }
        Ok(())
    }

    fn keep_base(
        &self,
        fields: &Deque<FieldData>,
        base: &Placements,
        output: &mut Placements,
    ) -> Result<bool, BadAlloc> {
        let mut item = 0;
        while item != base.len() {
            let next_field = self.fields_.upper_bound_view(&base[item].offset);
            let previous = next_field.previous();
            let limit = match previous.entry() {
                Some((_, &field)) => fields.at(field).limit,
                None => 0,
            };
            if base[item].offset < limit {
                item += base[item..].partition_point(|entry| entry.offset < limit);
                if base[item - 1].offset.wrapping_add(base[item - 1].size) > limit {
                    return Ok(false);
                }
                continue;
            }
            if let Some((first, _)) = next_field.entry()
                && first < base[item].offset.wrapping_add(base[item].size)
            {
                return Ok(false);
            }
            let entry = &base[item];
            item += 1;
            if !self.keep_item(entry, output)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn keep_item(
        &self,
        entry: &StaticPlacement,
        output: &mut Placements,
    ) -> Result<bool, BadAlloc> {
        let mut patch = self.bits_.lower_bound_view(&entry.offset);
        if patch
            .entry()
            .is_none_or(|(offset, _)| offset >= entry.offset.wrapping_add(entry.size))
        {
            vector::push(output, *entry)?;
            return Ok(true);
        }
        if entry.item.kind != DataItemKind::Scalar || entry.size > 16 {
            return Ok(false);
        }
        let bits = entry.item.constant.bits;
        for i in 0..entry.size {
            let address = entry.offset.wrapping_add(i);
            let mut value = ((if i < 8 { bits.low } else { bits.high }) >> (8 * (i % 8))) as u8;
            if let Some((offset, byte)) = patch.entry()
                && offset == address
            {
                value = (value & !byte.mask) | byte.value;
                patch = patch.next();
            }
            if value != 0 {
                vector::push(output, BytePlacement(address, value))?;
            }
        }
        Ok(true)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RecordDataEvent {
    index: u64,
    base: usize,
    field: usize,
    enter: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct DataColumn {
    first: u64,
    limit: u64,
    index: u64,
}

// A zero replacement can affect only columns some source supplies with data.
struct StaticDataColumns {
    columns_: Vec<DataColumn>,
}

impl StaticDataColumns {
    fn new(ranges: Vec<DataColumn>) -> Self {
        let mut columns_ = ranges;
        sort(&mut columns_, |a, b| a.first < b.first);
        let mut count = 0;
        let mut index = 0;
        for i in 0..columns_.len() {
            let mut column = columns_[i];
            if count != 0 && column.first <= columns_[count - 1].limit {
                let previous = &mut columns_[count - 1];
                previous.limit = previous.limit.max(column.limit);
                index = previous.index.wrapping_add(previous.limit - previous.first);
            } else {
                column.index = index;
                index = index.wrapping_add(column.limit - column.first);
                columns_[count] = column;
                count += 1;
            }
        }
        columns_.truncate(count);
        Self { columns_ }
    }

    fn project(&self, bit: u64) -> u64 {
        let after = self.columns_.partition_point(|column| column.first <= bit);
        if after == 0 {
            return 0;
        }
        let column = &self.columns_[after - 1];
        column
            .index
            .wrapping_add(bit.min(column.limit) - column.first)
    }

    fn physical_bit(&self, index: u64) -> u64 {
        let after = self
            .columns_
            .partition_point(|column| column.index <= index);
        let column = &self.columns_[after - 1];
        column.first.wrapping_add(index - column.index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct StaticLayer {
    base: usize,
    field: usize,
    first: u64,
    limit: u64,
    has_data: bool,
}

impl Default for StaticLayer {
    fn default() -> Self {
        Self {
            base: NO_INDEX,
            field: NO_INDEX,
            first: 0,
            limit: 0,
            has_data: false,
        }
    }
}

const kZeroStaticLayer: u32 = 0;

fn AppendMaskedByte(
    mut byte: ByteWrite,
    first: u64,
    limit: u64,
    out: &mut FieldData,
) -> Result<(), BadAlloc> {
    let at = byte.offset.wrapping_mul(8);
    let lo = first.max(at);
    let hi = limit.min(at.wrapping_add(8));
    if lo >= hi {
        return Ok(());
    }
    let mask = ((0xffu32 << (lo - at)) & (0xffu32 >> (at + 8 - hi))) as u8;
    byte.mask &= mask;
    byte.value &= byte.mask;
    if byte.value != 0 {
        out.bits.push(byte)?;
    }
    Ok(())
}

fn AppendItemSlice(
    entry: &StaticPlacement,
    first: u64,
    limit: u64,
    out: &mut FieldData,
) -> Result<bool, BadAlloc> {
    if first <= entry.offset.wrapping_mul(8)
        && entry.offset.wrapping_add(entry.size).wrapping_mul(8) <= limit
    {
        vector::push(&mut out.items, *entry)?;
        return Ok(true);
    }
    if entry.item.kind != DataItemKind::Scalar || entry.size > 16 {
        return Ok(false);
    }
    let bits = entry.item.constant.bits;
    for i in 0..entry.size {
        let value = ((if i < 8 { bits.low } else { bits.high }) >> (8 * (i % 8))) as u8;
        AppendMaskedByte(
            ByteWrite {
                offset: entry.offset.wrapping_add(i),
                mask: 0xff,
                value,
            },
            first,
            limit,
            out,
        )?;
    }
    Ok(true)
}

fn AppendPlacementsSlice(
    items: &Placements,
    offset: u64,
    first: u64,
    limit: u64,
    out: &mut FieldData,
) -> Result<bool, BadAlloc> {
    let at = first.wrapping_sub(offset.wrapping_mul(8));
    let mut item =
        items.partition_point(|entry| entry.offset.wrapping_add(entry.size).wrapping_mul(8) <= at);
    while item != items.len() && offset.wrapping_add(items[item].offset).wrapping_mul(8) < limit {
        let mut placement = items[item];
        placement.offset = placement.offset.wrapping_add(offset);
        if !AppendItemSlice(&placement, first, limit, out)? {
            return Ok(false);
        }
        item += 1;
    }
    Ok(true)
}

fn SliceRepeatedCells(
    cells: &Deque<Placements>,
    source: &FieldData,
    first: u64,
    limit: u64,
    out: &mut FieldData,
) -> Result<bool, BadAlloc> {
    let origin = source.first.wrapping_mul(8);
    let stride = source.stride.wrapping_mul(8);
    let left = first - (first - origin) % stride;
    let right = limit - (limit - origin) % stride;
    let begin = if first == left {
        first
    } else {
        limit.min(left.wrapping_add(stride))
    };
    let repeated = cells.at(source.repeated);
    // Keep the interior cells repeated. Only boundary cells can be cut.
    if first < begin && !AppendPlacementsSlice(repeated, left / 8, first, begin, out)? {
        return Ok(false);
    }
    if begin < right {
        out.first = begin / 8;
        out.limit = right / 8;
        out.repeated = source.repeated;
        out.stride = source.stride;
    }
    if begin <= right && right < limit {
        return AppendPlacementsSlice(repeated, right / 8, right, limit, out);
    }
    Ok(true)
}

fn SliceStaticLayer(
    bases: &Deque<Placements>,
    cells: &Deque<Placements>,
    fields: &Deque<FieldData>,
    source: &StaticLayer,
    first: u64,
    limit: u64,
    out: &mut FieldData,
) -> Result<bool, BadAlloc> {
    if source.field != NO_INDEX {
        let field = fields.at(source.field);
        if field.repeated != NO_INDEX {
            if !SliceRepeatedCells(cells, field, first, limit, out)? {
                return Ok(false);
            }
        } else {
            if !AppendPlacementsSlice(&field.items, 0, first, limit, out)? {
                return Ok(false);
            }
            for &byte in field.bits.iter() {
                AppendMaskedByte(byte, first, limit, out)?;
            }
        }
    } else if source.base != NO_INDEX
        && !AppendPlacementsSlice(bases.at(source.base), 0, first, limit, out)?
    {
        return Ok(false);
    }
    if out.repeated == NO_INDEX && !out.items.is_empty() {
        out.first = out.items[0].offset;
        let last = out.items.last().must();
        out.limit = last.offset.wrapping_add(last.size);
    }
    Ok(true)
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub(super) fn static_c_value(
        &self,
        value: &ConstValueDraft<'u>,
        out: &mut StaticValue<'u>,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        *out = crate::compat::zeroed::zeroed();
        match value.kind {
            ValueKind::Integer => {
                out.kind = StaticValueKind::Integer;
                out.bits = value.bits();
                out.high = value.high_bits();
                let mut kind = IntegralKind::new(0, false, false, false);
                if value.bits() >> 63 != 0
                    && value
                        .r#type()
                        .is_some_and(|ty| IntegralKindOf(ty, &mut kind))
                    && kind.bits <= 64
                    && kind.is_signed
                {
                    out.high = u64::MAX;
                }
                Ok(true)
            }
            ValueKind::Floating => {
                out.kind = StaticValueKind::Floating;
                out.floating = value.floating();
                Ok(true)
            }
            ValueKind::Binary128 => {
                out.kind = StaticValueKind::Soft;
                out.bits = value.bits();
                out.high = value.high_bits();
                Ok(true)
            }
            ValueKind::Pointer => {
                if value.root == RootKind::Null {
                    out.kind = StaticValueKind::Null;
                    return Ok(true);
                }
                if value.root == RootKind::AbsoluteAddress {
                    out.kind = StaticValueKind::Integer;
                    out.bits = value.address_offset() as u64;
                    return Ok(true);
                }
                let mut item = zero_data_item();
                if !crate::compat::cpp_try!(self.constant_item(
                    value.r#type(),
                    value,
                    &mut item,
                    location,
                )) {
                    return Ok(false);
                }
                out.kind = StaticValueKind::Address;
                out.symbol = item.address;
                out.offset = item.amount;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

struct CStaticData<'s, 'p, 'a, 'u> {
    lowering_: &'s UnitLowering<'p, 'a, 'u>,
    pointer_bytes_: u8,
    visible_: Placements,
    sample_: StaticData,
}

impl<'s, 'p, 'a, 'u> CStaticData<'s, 'p, 'a, 'u> {
    fn new(lowering: &'s UnitLowering<'p, 'a, 'u>) -> Self {
        let pointer_bytes = lowering.program_.pointer_type().pointer_bytes() as u8;
        Self {
            lowering_: lowering,
            pointer_bytes_: pointer_bytes,
            sample_: StaticData::default(),
            visible_: Vec::new(),
        }
    }

    fn array(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let plan_view = plan.get();
        if !plan_view.value.is_null() {
            return Ok(false);
        }
        let ty = plan_view.r#type.get().must();
        let width = self.lowering_.size_of(ty.element_type().must(), 0)?;
        let mut bases = Deque::new()?;
        let mut cells = Deque::new()?;
        let mut fields = Deque::new()?;
        let mut events = Vec::new();
        if !self.base_events(plan, width, &mut bases, &mut events, false)? {
            return Ok(false);
        }
        let has_base = !events.is_empty();
        let layered = plan_view.projection == CInitializerProjection::NestedFields;
        let ready = if plan_view.projection == CInitializerProjection::Rectangles {
            self.rectangle_events(plan, has_base, &mut cells, &mut fields, &mut events)?
        } else {
            self.field_events(plan, has_base || layered, &mut fields, &mut events)?
        };
        if !ready {
            return Ok(false);
        }
        let count = ty.bound;
        if layered {
            return self.emit_layered(&events, &bases, (&cells, &fields), (width, count), out);
        }
        self.emit_rows(
            &mut events,
            &bases,
            (Some(&cells), &fields),
            (width, count),
            out,
        )
    }

    fn record(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let plan_view = plan.get();
        let ty = plan_view.r#type.get().must();
        let Some(record) = ClassOfRef(ty) else {
            return Ok(false);
        };
        if record.key.get() == TokenKind::KW_UNION {
            return Ok(false);
        }
        let mut base = Vec::new();
        let source =
            CInitializerOf(StaticCompoundInitializer(plan_view.value.node()).map(Node::upcast));
        let width = if let Some(source) = source {
            self.lowering_.c_initializer_size(source)?
        } else {
            self.lowering_.size_of(ty, 0)?
        };
        self.sample_.items.clear();
        if !Self::record_value(
            self.lowering_,
            ty,
            plan_view.value.node(),
            &mut self.sample_,
        )? || !CollectPlacements(&self.sample_, 0, width, self.pointer_bytes_, &mut base)?
        {
            return Ok(false);
        }
        let width = self.lowering_.c_initializer_size(plan)?;
        self.record_members(plan, &base, width, true, out)
    }

    fn record_members(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        base: &Placements,
        width: u64,
        inherited: bool,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let mut fields = Deque::new()?;
        let mut active = ActiveRecordData::default();
        for child in plan.get().record_children() {
            let child_init = child.initializer.handle().must();
            if inherited && !child_init.get().starts_value.get() {
                return Ok(false);
            }
            let field_idx = fields.emplace_back_index(FieldData::default)?;
            if !self.prepare_field(child.member.get(), child_init, 0, fields.at_mut(field_idx))? {
                return Ok(false);
            }
            active.change(&fields, None, field_idx, true)?;
        }
        Ok(self.render_row(&active, &fields, None, base, width, out)?)
    }

    fn record_value(
        lowering: &'s UnitLowering<'p, 'a, 'u>,
        ty: &'u Type,
        expr: Option<Node<'u, Expr>>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let value = CInitializerOperand(expr);
        let record = ClassOfRef(ty);
        let start = out.items.len();
        let literal = StaticCompoundInitializer(value);
        if let Some(record) = record
            && record.key.get() != TokenKind::KW_UNION
            && let Some(literal) = literal
        {
            let source = CInitializerOf(Some(literal.upcast()));
            if let Some(source) = source {
                let mut writer = Self::new(lowering);
                let width = lowering.c_initializer_size(source)?;
                if writer.record_members(source, &Vec::new(), width, false, out)? {
                    return Ok(true);
                }
            } else {
                let mut next = 0;
                if lowering.static_aggregate(ty, Some(literal), &mut next, out, None, true)? {
                    return Ok(true);
                }
            }
        } else if let Some(value) = value
            && lowering.static_element(ty, value, out)?
        {
            return Ok(true);
        }
        out.items.truncate(start);
        let mut interpreter = ConstantInterpreter::new(lowering.analyzer())?;
        let Some(value) = value else {
            return Ok(false);
        };
        let Some(constant) = interpreter.evaluate_c_initializer(value)? else {
            return Ok(false);
        };
        lowering.constant_data(ty, constant, out, value.get().location)
    }

    fn source_value(
        lowering: &'s UnitLowering<'p, 'a, 'u>,
        plan: GraphRef<'u, CInitializer>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let plan_view = plan.get();
        if !plan_view.value.is_null()
            && plan_view.children.is_empty()
            && ClassOfRef(plan_view.r#type.get().must()).is_some()
        {
            return Self::record_value(
                lowering,
                plan_view.r#type.get().must(),
                plan_view.value.node(),
                out,
            );
        }
        lowering.static_c_initializer(plan, out)
    }

    fn base_events(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        width: u64,
        bases: &mut Deque<Placements>,
        events: &mut Vec<RecordDataEvent>,
        inherited: bool,
    ) -> Result<bool, SymbolFailure> {
        let mut saved = PointerMap::new();
        let plan_view = plan.get();
        let point_updates = inherited && plan_view.projection == CInitializerProjection::None;
        for span in plan_view.array_children() {
            let child_init = span.initializer.handle().must();
            if point_updates && !child_init.get().replaces_value() {
                continue;
            }
            let mut entry = saved.find(child_init.as_ptr().cast());
            if entry == PointerMap::kMissing {
                let idx = bases.emplace_back_index(Vec::new)?;
                entry = idx as u32;
                self.sample_.items.clear();
                if !Self::source_value(self.lowering_, child_init, &mut self.sample_)?
                    || !CollectPlacements(
                        &self.sample_,
                        0,
                        width,
                        self.pointer_bytes_,
                        bases.at_mut(idx),
                    )?
                {
                    return Ok(false);
                }
                saved.set(child_init.as_ptr().cast(), entry)?;
            }
            let base = entry as usize;
            if inherited || !bases.at(base).is_empty() {
                vector::push(
                    events,
                    RecordDataEvent {
                        index: span.index,
                        base,
                        field: NO_INDEX,
                        enter: true,
                    },
                )?;
                vector::push(
                    events,
                    RecordDataEvent {
                        index: span.limit,
                        base,
                        field: NO_INDEX,
                        enter: false,
                    },
                )?;
            }
        }
        Ok(true)
    }

    fn field_events(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        has_base: bool,
        fields: &mut Deque<FieldData>,
        events: &mut Vec<RecordDataEvent>,
    ) -> Result<bool, SymbolFailure> {
        let mut saved = PointerMap::new();
        let lanes = CInitializer::field_spans(plan).unwrap_or(&[]);
        for lane in lanes {
            if lane.kind() != CInitializerFieldKind::Value {
                if lane.kind() == CInitializerFieldKind::ResetVariant {
                    let field_idx = fields.emplace_back_index(FieldData::default)?;
                    let size = self.lowering_.size_of(lane.owner.get().must(), 0)?;
                    {
                        let entry = fields.at_mut(field_idx);
                        entry.first = lane.offset;
                        entry.limit = lane.offset.wrapping_add(size);
                    }
                    for span in lane.spans() {
                        vector::push(
                            events,
                            RecordDataEvent {
                                index: span.index,
                                base: NO_INDEX,
                                field: field_idx,
                                enter: true,
                            },
                        )?;
                        vector::push(
                            events,
                            RecordDataEvent {
                                index: span.limit,
                                base: NO_INDEX,
                                field: field_idx,
                                enter: false,
                            },
                        )?;
                    }
                }
                continue;
            }
            for span in lane.spans() {
                let child_init = span.initializer.handle().must();
                let mut entry = saved.find(child_init.as_ptr().cast());
                if entry == PointerMap::kMissing {
                    let idx = fields.emplace_back_index(FieldData::default)?;
                    entry = idx as u32;
                    if !self.prepare_field(
                        lane.member.get(),
                        child_init,
                        lane.offset,
                        fields.at_mut(idx),
                    )? {
                        return Ok(false);
                    }
                    saved.set(child_init.as_ptr().cast(), entry)?;
                }
                let field_idx = entry as usize;
                if has_base || fields.at(field_idx).has_data(None) {
                    vector::push(
                        events,
                        RecordDataEvent {
                            index: span.index,
                            base: NO_INDEX,
                            field: field_idx,
                            enter: true,
                        },
                    )?;
                    vector::push(
                        events,
                        RecordDataEvent {
                            index: span.limit,
                            base: NO_INDEX,
                            field: field_idx,
                            enter: false,
                        },
                    )?;
                }
            }
        }
        Ok(true)
    }

    fn rectangle_events(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        has_base: bool,
        cells: &mut Deque<Placements>,
        fields: &mut Deque<FieldData>,
        events: &mut Vec<RecordDataEvent>,
    ) -> Result<bool, SymbolFailure> {
        let stride = self.lowering_.size_of(
            plan.get()
                .r#type
                .get()
                .must()
                .element_type()
                .must()
                .element_type()
                .must(),
            0,
        )?;
        let mut saved = PointerMap::new();
        let rectangles = CInitializer::rectangles(plan).unwrap_or(&[]);
        for rectangle in rectangles {
            let child_init = rectangle.initializer.handle().must();
            let mut entry = saved.find(child_init.as_ptr().cast());
            if entry == PointerMap::kMissing {
                let idx = cells.emplace_back_index(Vec::new)?;
                entry = idx as u32;
                self.sample_.items.clear();
                if !Self::source_value(self.lowering_, child_init, &mut self.sample_)?
                    || !CollectPlacements(
                        &self.sample_,
                        0,
                        stride,
                        self.pointer_bytes_,
                        cells.at_mut(idx),
                    )?
                {
                    return Ok(false);
                }
                saved.set(child_init.as_ptr().cast(), entry)?;
            }
            let cell_idx = entry as usize;
            if stride == 0 || (!has_base && cells.at(cell_idx).is_empty()) {
                continue;
            }
            let field_idx = fields.emplace_back_index(FieldData::default)?;
            {
                let entry = fields.at_mut(field_idx);
                entry.first = rectangle.column.wrapping_mul(stride);
                entry.limit = rectangle.column_limit.wrapping_mul(stride);
                entry.stride = stride;
                entry.repeated = cell_idx;
            }
            vector::push(
                events,
                RecordDataEvent {
                    index: rectangle.row,
                    base: NO_INDEX,
                    field: field_idx,
                    enter: true,
                },
            )?;
            vector::push(
                events,
                RecordDataEvent {
                    index: rectangle.row_limit,
                    base: NO_INDEX,
                    field: field_idx,
                    enter: false,
                },
            )?;
        }
        Ok(true)
    }

    fn prepare_field(
        &mut self,
        member: Option<&'u DataMember>,
        plan: GraphRef<'u, CInitializer>,
        offset: u64,
        out: &mut FieldData,
    ) -> Result<bool, SymbolFailure> {
        let variable = member.map(|record| record.variable.get_as::<VariableEntity>().must());
        if let Some(member_ref) = member
            && member_ref.bit_field.get()
        {
            return self.prepare_bits(
                member_ref,
                variable.must(),
                plan.get().value.node(),
                offset,
                out,
            );
        }
        let size = self.lowering_.c_initializer_size(plan)?;
        out.first = match variable {
            None => offset,
            Some(variable) => offset.wrapping_add(self.lowering_.member_offset(variable, 0)?),
        };
        out.limit = out.first.wrapping_add(size);
        self.sample_.items.clear();
        Ok(Self::source_value(self.lowering_, plan, &mut self.sample_)?
            && CollectPlacements(
                &self.sample_,
                out.first,
                size,
                self.pointer_bytes_,
                &mut out.items,
            )?)
    }

    fn prepare_bits(
        &mut self,
        member: &'u DataMember,
        variable: &'u VariableEntity,
        mut expr: Option<Node<'u, Expr>>,
        parent_offset: u64,
        out: &mut FieldData,
    ) -> Result<bool, SymbolFailure> {
        if let Some(e) = expr
            && let Some(init) = e.downcast::<BracedInitList>()
        {
            expr = init.get().elements.get(0).and_then(|element| element.get());
        }
        let mut value: StaticValue<'u> = crate::compat::zeroed::zeroed();
        if member.width.get() > 128 {
            return Ok(false);
        }
        if let Some(e) = expr
            && (!self.lowering_.static_converted(
                e,
                variable.base.r#type.get().must().unqualified_type(),
                &mut value,
                false,
            )? || value.kind != StaticValueKind::Integer)
        {
            return Ok(false);
        }
        let bit = parent_offset
            .wrapping_mul(8)
            .wrapping_add(self.lowering_.member_bit_offset(variable, 0)?);
        out.bit_first = bit;
        out.bit_limit = bit.wrapping_add(member.width.get());
        let bytes = &mut out.bits;
        for k in 0..member.width.get() {
            let position = bit.wrapping_add(k);
            let offset = position / 8;
            if bytes
                .as_slice()
                .last()
                .is_none_or(|byte| byte.offset != offset)
            {
                bytes.push(ByteWrite {
                    offset,
                    mask: 0,
                    value: 0,
                })?;
            }
            let mask = 1u8 << (position % 8);
            let byte = bytes.as_mut_slice().last_mut().must();
            byte.mask |= mask;
            if ((if k < 64 { value.bits } else { value.high }) >> (k % 64)) & 1 != 0 {
                byte.value |= mask;
            }
        }
        Ok(true)
    }

    fn emit_layered(
        &mut self,
        events: &[RecordDataEvent],
        bases: &Deque<Placements>,
        (cells, fields): (&Deque<Placements>, &Deque<FieldData>),
        (width, count): (u64, u64),
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        if width > u64::MAX / 8 {
            return Ok(false);
        }
        let mut sources = sequence::copy(&[StaticLayer::default()])?;
        let mut occupied = Vec::new();
        let mut writes = Vec::new();
        Self::collect_writes(
            events,
            bases,
            (cells, fields),
            width,
            &mut sources,
            &mut writes,
            Some(&mut occupied),
        )?;
        let columns = StaticDataColumns::new(occupied);
        let mut retained = 0;
        for i in 0..writes.len() {
            let mut write = writes[i];
            write.column = columns.project(write.column);
            write.column_limit = columns.project(write.column_limit);
            if write.column < write.column_limit {
                writes[retained] = write;
                retained += 1;
            }
        }
        writes.truncate(retained);
        let mut rectangles = WinningInitializerRectangles(&writes, kZeroStaticLayer)?;
        for rectangle in &mut rectangles {
            rectangle.column = columns.physical_bit(rectangle.column);
            rectangle.column_limit = columns
                .physical_bit(rectangle.column_limit - 1)
                .wrapping_add(1);
        }
        self.render_layered(
            &rectangles,
            &sources,
            bases,
            (cells, fields),
            (width, count),
            out,
        )
    }

    fn collect_writes(
        events: &[RecordDataEvent],
        bases: &Deque<Placements>,
        (cells, fields): (&Deque<Placements>, &Deque<FieldData>),
        width: u64,
        sources: &mut Vec<StaticLayer>,
        writes: &mut Vec<CArrayRectangle>,
        mut occupied: Option<&mut Vec<DataColumn>>,
    ) -> Result<(), BadAlloc> {
        let mut saved = PointerMap::new();
        for i in (0..events.len()).step_by(2) {
            let enter = &events[i];
            let key: *const c_void = if enter.field != NO_INDEX {
                ptr::from_ref(fields.at(enter.field)).cast()
            } else {
                ptr::from_ref(bases.at(enter.base)).cast()
            };
            let mut source = saved.find(key);
            if source == PointerMap::kMissing {
                source = sources.len() as u32;
                vector::push(
                    sources,
                    Self::static_layer(enter, bases, cells, fields, width),
                )?;
                if let Some(occupied) = &mut occupied {
                    Self::collect_occupied(bases, fields, sources.last().must(), occupied)?;
                }
                saved.set(key, source)?;
            }
            let layer = &sources[source as usize];
            if layer.first < layer.limit {
                vector::push(
                    writes,
                    CArrayRectangle {
                        row: enter.index,
                        row_limit: events[i + 1].index,
                        column: layer.first,
                        column_limit: layer.limit,
                        value: if layer.has_data {
                            source
                        } else {
                            kZeroStaticLayer
                        },
                    },
                )?;
            }
        }
        Ok(())
    }

    fn render_layered(
        &mut self,
        rectangles: &[CArrayRectangle],
        sources: &[StaticLayer],
        bases: &Deque<Placements>,
        (cells, source_fields): (&Deque<Placements>, &Deque<FieldData>),
        (width, count): (u64, u64),
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let mut fields = Deque::new()?;
        let mut visible = Vec::new();
        for rectangle in rectangles {
            let field_idx = fields.emplace_back_index(FieldData::default)?;
            if !SliceStaticLayer(
                bases,
                cells,
                source_fields,
                &sources[rectangle.value as usize],
                rectangle.column,
                rectangle.column_limit,
                fields.at_mut(field_idx),
            )? {
                return Ok(false);
            }
            if !fields.at(field_idx).has_data(Some(cells)) {
                fields.pop_back();
            } else {
                vector::push(
                    &mut visible,
                    RecordDataEvent {
                        index: rectangle.row,
                        base: NO_INDEX,
                        field: field_idx,
                        enter: true,
                    },
                )?;
                vector::push(
                    &mut visible,
                    RecordDataEvent {
                        index: rectangle.row_limit,
                        base: NO_INDEX,
                        field: field_idx,
                        enter: false,
                    },
                )?;
            }
        }
        self.emit_rows(
            &mut visible,
            bases,
            (Some(cells), &fields),
            (width, count),
            out,
        )
    }

    fn static_layer(
        event: &RecordDataEvent,
        bases: &Deque<Placements>,
        cells: &Deque<Placements>,
        fields: &Deque<FieldData>,
        width: u64,
    ) -> StaticLayer {
        if event.field == NO_INDEX {
            return StaticLayer {
                base: event.base,
                field: NO_INDEX,
                first: 0,
                limit: width.wrapping_mul(8),
                has_data: !bases.at(event.base).is_empty(),
            };
        }
        let field = fields.at(event.field);
        let has_data = field.has_data(Some(cells));
        if !field.bits.is_empty() {
            return StaticLayer {
                base: NO_INDEX,
                field: event.field,
                first: field.bit_first,
                limit: field.bit_limit,
                has_data,
            };
        }
        StaticLayer {
            base: NO_INDEX,
            field: event.field,
            first: field.first.wrapping_mul(8),
            limit: field.limit.wrapping_mul(8),
            has_data,
        }
    }

    fn collect_occupied(
        bases: &Deque<Placements>,
        fields: &Deque<FieldData>,
        layer: &StaticLayer,
        occupied: &mut Vec<DataColumn>,
    ) -> Result<(), BadAlloc> {
        let items: &[StaticPlacement] = if layer.field != NO_INDEX {
            &fields.at(layer.field).items
        } else if layer.base != NO_INDEX {
            bases.at(layer.base)
        } else {
            &[]
        };
        for placement in items {
            vector::push(
                occupied,
                DataColumn {
                    first: placement.offset.wrapping_mul(8),
                    limit: placement
                        .offset
                        .wrapping_add(placement.size)
                        .wrapping_mul(8),
                    index: 0,
                },
            )?;
        }
        if layer.has_data && layer.field != NO_INDEX {
            let field = fields.at(layer.field);
            if field.repeated != NO_INDEX || !field.bits.is_empty() {
                vector::push(
                    occupied,
                    DataColumn {
                        first: layer.first,
                        limit: layer.limit,
                        index: 0,
                    },
                )?;
            }
        }
        Ok(())
    }

    fn emit_rows(
        &mut self,
        events: &mut [RecordDataEvent],
        bases: &Deque<Placements>,
        (cells, fields): (Option<&Deque<Placements>>, &Deque<FieldData>),
        (width, count): (u64, u64),
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        sort(events, |a, b| {
            if a.index == b.index {
                !a.enter && b.enter
            } else {
                a.index < b.index
            }
        });
        let mut active = ActiveRecordData::default();
        let empty: Placements = Vec::new();
        let mut base_idx = NO_INDEX;
        let mut row = StaticData::default();
        let mut event = 0;
        let mut index = 0;
        while index < count {
            while event != events.len() && events[event].index == index {
                let change = events[event];
                event += 1;
                if change.field != NO_INDEX {
                    active.change(fields, cells, change.field, change.enter)?;
                } else {
                    base_idx = if change.enter { change.base } else { NO_INDEX };
                }
            }
            let limit = if event == events.len() {
                count
            } else {
                events[event].index
            };
            row.items.clear();
            let base = if base_idx != NO_INDEX {
                bases.at(base_idx)
            } else {
                &empty
            };
            if !self.render_row(&active, fields, cells, base, width, &mut row)? {
                return Ok(false);
            }
            if self.visible_.is_empty() {
                row.items.clear();
            }
            ProgramLowering::append_c_initializer_repeat(&row, limit - index, width, out)?;
            index = limit;
        }
        Ok(true)
    }

    fn render_row(
        &mut self,
        active: &ActiveRecordData,
        fields: &Deque<FieldData>,
        cells: Option<&Deque<Placements>>,
        base: &Placements,
        width: u64,
        out: &mut StaticData,
    ) -> Result<bool, BadAlloc> {
        if !active.render(fields, cells, base, &mut self.visible_)? {
            return Ok(false);
        }
        let mut position = 0;
        for entry in &self.visible_ {
            let end = entry.offset.wrapping_add(entry.size);
            if entry.offset < position || end > width {
                return Ok(false);
            }
            ProgramLowering::append_zero(entry.offset - position, out)?;
            ProgramLowering::append_item(&entry.item, out)?;
            position = end;
        }
        ProgramLowering::append_zero(width - position, out)?;
        Ok(true)
    }
}

struct StaticLayerStorage {
    fields: Deque<FieldData>,
    cells: Deque<Placements>,
    bases: Deque<Placements>,
}

const kUnwrittenStaticLayer: u32 = u32::MAX;

struct Extent {
    row: u64,
    row_limit: u64,
    column: u64,
    column_limit: u64,
}

impl Extent {
    fn include(&mut self, other: &Extent) {
        self.row = self.row.min(other.row);
        self.row_limit = self.row_limit.max(other.row_limit);
        self.column = self.column.min(other.column);
        self.column_limit = self.column_limit.max(other.column_limit);
    }

    fn covered_by(&self, write: &CArrayRectangle) -> bool {
        write.row <= self.row
            && self.row_limit <= write.row_limit
            && write.column <= self.column
            && self.column_limit <= write.column_limit
    }
}

struct Block {
    writes: Vec<CArrayRectangle>,
    before: u32,
    layers: u32,
    extent: Extent,
}

impl Block {
    fn single_write(&self) -> Option<&CArrayRectangle> {
        if self.writes.len() == 1 {
            Some(&self.writes[0])
        } else {
            None
        }
    }
}

struct History {
    blocks: Vec<Block>,
    sources: Vec<StaticLayer>,
    storage: StaticLayerStorage,
    prefixes: PointerMap,
    indices: PointerMap,
}

impl History {
    fn append(
        &mut self,
        layer: *const CArrayConstant,
        before: u32,
        writes: Vec<CArrayRectangle>,
    ) -> Result<u32, BadAlloc> {
        let mut block = Block {
            writes,
            before,
            layers: 1,
            extent: Extent {
                row: u64::MAX,
                row_limit: 0,
                column: u64::MAX,
                column_limit: 0,
            },
        };
        for write in &block.writes {
            block.extent.include(&Extent {
                row: write.row,
                row_limit: write.row_limit,
                column: write.column,
                column_limit: write.column_limit,
            });
        }
        // Power-of-two blocks are shared even when siblings emit out of order.
        // A zero write still masks data from any earlier block.
        let mut combined = Vec::new();
        while block.before != PointerMap::kMissing
            && self.blocks[block.before as usize].layers == block.layers
        {
            let older = &self.blocks[block.before as usize];
            let covering = block.single_write();
            if !older.writes.is_empty()
                && covering.is_none_or(|write| !older.extent.covered_by(write))
            {
                sequence::assign(&mut combined, &older.writes)?;
                sequence::insert(&mut combined, &block.writes)?;
                block.writes = WinningInitializerRectangles(&combined, kUnwrittenStaticLayer)?;
                block.extent.include(&older.extent);
            }
            block.before = older.before;
            block.layers = block.layers.wrapping_add(older.layers);
        }
        let index = self.blocks.len() as u32;
        vector::push(&mut self.blocks, block)?;
        self.indices.set(layer.cast(), index)?;
        Ok(index)
    }

    fn visible(&self, mut index: u32) -> Result<Vec<CArrayRectangle>, BadAlloc> {
        let mut order = SmallList::<u32, 32>::new();
        order.push(index)?;
        let mut count = self.blocks[index as usize].writes.len();
        let covering = self.blocks[index as usize].single_write();
        index = self.blocks[index as usize].before;
        while index != PointerMap::kMissing {
            let block = &self.blocks[index as usize];
            if !covering.is_some_and(|write| block.extent.covered_by(write)) {
                order.push(index)?;
                count += block.writes.len();
            }
            index = block.before;
        }
        let mut writes = Vec::new();
        vector::reserve(&mut writes, count)?;
        for &index in order.iter().rev() {
            let block = &self.blocks[index as usize].writes;
            sequence::insert(&mut writes, block)?;
        }
        WinningInitializerRectangles(&writes, kZeroStaticLayer)
    }
}

pub(super) struct CArrayImages {
    histories: Vec<NullableOwned<History>>,
    types: PointerMap,
}

impl<'s, 'p, 'a, 'u> CStaticData<'s, 'p, 'a, 'u> {
    fn constant_array(
        &mut self,
        ty: &'u Type,
        array: &'u CArrayConstant,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        if array.previous.is_null() && array.patches.is_null() {
            return self.array(array.initializer.handle().must(), out);
        }
        let width = self.lowering_.size_of(ty.element_type().must(), 0)?;
        if width > u64::MAX / 8 {
            return Ok(false);
        }
        let (entry, taken_history) = {
            let mut owner = self.lowering_.c_array_images_.try_borrow_mut().must();
            if owner.is_null() {
                owner.reset(Some(Owned::try_new_with::<SymbolFailure>(|| {
                    Ok(CArrayImages {
                        types: PointerMap::new(),
                        histories: Vec::new(),
                    })
                })?));
            }
            let images = owner.get_mut().must();
            let entry = images.types.find(ptr::from_ref(ty).cast());
            if entry == PointerMap::kMissing {
                let next = images.histories.len() as u32;
                images.types.set(ptr::from_ref(ty).cast(), next)?;
                vector::push(&mut images.histories, NullableOwned::default())?;
                (None, NullableOwned::default())
            } else {
                let slot = &mut images.histories[entry as usize];
                if slot.is_null() {
                    slot.reset(Some(Owned::try_new_with::<SymbolFailure>(|| {
                        let storage = StaticLayerStorage {
                            bases: Deque::new()?,
                            cells: Deque::new()?,
                            fields: Deque::new()?,
                        };
                        Ok(History {
                            indices: PointerMap::new(),
                            prefixes: PointerMap::new(),
                            storage,
                            sources: sequence::copy(&[StaticLayer::default()])?,
                            blocks: Vec::new(),
                        })
                    })?));
                }
                (Some(entry as usize), std::mem::take(slot))
            }
        };
        let Some(entry) = entry else {
            return self.emit_single_array(array, ty, width, out);
        };
        struct RestoreHistory<'r> {
            images: &'r RefCell<NullableOwned<CArrayImages>>,
            entry: usize,
            history: NullableOwned<History>,
        }
        impl Drop for RestoreHistory<'_> {
            fn drop(&mut self) {
                let history = std::mem::take(&mut self.history);
                let mut owner = self.images.try_borrow_mut().must();
                owner.get_mut().must().histories[self.entry] = history;
            }
        }
        let mut guard = RestoreHistory {
            images: &self.lowering_.c_array_images_,
            entry,
            history: taken_history,
        };
        self.emit_shared_array(array, ty, width, guard.history.get_mut().must(), out)
    }

    fn emit_single_array(
        &mut self,
        array: &'u CArrayConstant,
        ty: &'u Type,
        width: u64,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let mut layers = Vec::new();
        let mut current = Some(array);
        while let Some(layer) = current {
            vector::push(&mut layers, layer)?;
            current = layer.previous.get();
        }
        let mut storage = StaticLayerStorage {
            bases: Deque::new()?,
            cells: Deque::new()?,
            fields: Deque::new()?,
        };
        let mut saved = PointerMap::new();
        let mut events = Vec::new();
        for &layer in layers.iter().rev() {
            if !self.prepare_layer(layer, ty, width, &mut storage, &mut saved, &mut events)? {
                return Ok(false);
            }
        }
        self.emit_layered(
            &events,
            &storage.bases,
            (&storage.cells, &storage.fields),
            (width, ty.bound),
            out,
        )
    }

    fn emit_shared_array(
        &mut self,
        array: &'u CArrayConstant,
        ty: &'u Type,
        width: u64,
        history: &mut History,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let mut layers = Vec::new();
        let mut block = PointerMap::kMissing;
        let mut current = Some(array);
        while let Some(layer) = current {
            block = history.indices.find(ptr::from_ref(layer).cast());
            if block != PointerMap::kMissing {
                break;
            }
            vector::push(&mut layers, layer)?;
            current = layer.previous.get();
        }
        let mut events = Vec::new();
        for &layer in layers.iter().rev() {
            events.clear();
            if !self.prepare_layer(
                layer,
                ty,
                width,
                &mut history.storage,
                &mut history.prefixes,
                &mut events,
            )? {
                return Ok(false);
            }
            let mut writes = Vec::new();
            Self::collect_writes(
                &events,
                &history.storage.bases,
                (&history.storage.cells, &history.storage.fields),
                width,
                &mut history.sources,
                &mut writes,
                None,
            )?;
            block = history.append(ptr::from_ref(layer), block, writes)?;
        }
        let visible = history.visible(block)?;
        self.render_layered(
            &visible,
            &history.sources,
            &history.storage.bases,
            (&history.storage.cells, &history.storage.fields),
            (width, ty.bound),
            out,
        )
    }

    fn prepare_layer(
        &mut self,
        layer: &'u CArrayConstant,
        ty: &'u Type,
        width: u64,
        storage: &mut StaticLayerStorage,
        saved: &mut PointerMap,
        events: &mut Vec<RecordDataEvent>,
    ) -> Result<bool, SymbolFailure> {
        let element = ty.element_type().must();
        let add_value = |this: &mut Self,
                         bases: &mut Deque<Placements>,
                         saved: &mut PointerMap,
                         events: &mut Vec<RecordDataEvent>,
                         first,
                         limit,
                         value: &'u ConstValue|
         -> Result<bool, SymbolFailure> {
            let mut entry = saved.find(ptr::from_ref(value).cast());
            if entry == PointerMap::kMissing {
                let idx = bases.emplace_back_index(Vec::new)?;
                entry = idx as u32;
                this.sample_.items.clear();
                if !this
                    .lowering_
                    .constant_data(element, value, &mut this.sample_, 0)?
                    || !CollectPlacements(
                        &this.sample_,
                        0,
                        width,
                        this.pointer_bytes_,
                        bases.at_mut(idx),
                    )?
                {
                    return Ok(false);
                }
                saved.set(ptr::from_ref(value).cast(), entry)?;
            }
            let base = entry as usize;
            vector::push(
                events,
                RecordDataEvent {
                    index: first,
                    base,
                    field: NO_INDEX,
                    enter: true,
                },
            )?;
            vector::push(
                events,
                RecordDataEvent {
                    index: limit,
                    base,
                    field: NO_INDEX,
                    enter: false,
                },
            )?;
            Ok(true)
        };
        if let Some(prefix) = layer.prefix.get() {
            for (index, elem) in prefix
                .published_elements()
                .unwrap_or(&[])
                .iter()
                .enumerate()
            {
                if !add_value(
                    self,
                    &mut storage.bases,
                    saved,
                    events,
                    index as u64,
                    index as u64 + 1,
                    elem,
                )? {
                    return Ok(false);
                }
            }
        }
        if let Some(plan) = layer.initializer.handle() {
            let inherited = !layer.previous.is_null();
            if !plan.get().value.is_null()
                || !self.base_events(plan, width, &mut storage.bases, events, inherited)?
                || !self.layer_events(
                    plan,
                    inherited,
                    &mut storage.cells,
                    &mut storage.fields,
                    events,
                )?
            {
                return Ok(false);
            }
        }
        VisitCArrayPatches(
            layer.patches.get(),
            0,
            ty.bound,
            &mut |first, limit, value| {
                add_value(self, &mut storage.bases, saved, events, first, limit, value)
            },
        )
    }

    fn layer_events(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        inherited: bool,
        cells: &mut Deque<Placements>,
        fields: &mut Deque<FieldData>,
        events: &mut Vec<RecordDataEvent>,
    ) -> Result<bool, SymbolFailure> {
        let plan_view = plan.get();
        if plan_view.projection == CInitializerProjection::Rectangles {
            return self.rectangle_events(plan, true, cells, fields, events);
        }
        if plan_view.projection != CInitializerProjection::None {
            return self.field_events(plan, true, fields, events);
        }
        if inherited {
            for row in plan_view.array_children() {
                let child_init = row.initializer.handle().must();
                if !child_init.get().replaces_value()
                    && !self.point_events(child_init, row, 0, fields, events)?
                {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn point_events(
        &mut self,
        plan: GraphRef<'u, CInitializer>,
        row: &CInitializerArrayChild,
        offset: u64,
        fields: &mut Deque<FieldData>,
        events: &mut Vec<RecordDataEvent>,
    ) -> Result<bool, SymbolFailure> {
        let plan_view = plan.get();
        let ty = plan_view.r#type.get().must();
        let array = ty.kind == TypeKind::Array;
        let stride = if array {
            self.lowering_.size_of(ty.element_type().must(), 0)?
        } else {
            0
        };
        let count = if array {
            plan_view.array_children().len()
        } else {
            plan_view.record_children().len()
        };
        for i in 0..count {
            let (member, position, child_init) = if array {
                let subobject = &plan_view.array_children()[i];
                (
                    None,
                    offset.wrapping_add(stride.wrapping_mul(subobject.index)),
                    subobject.initializer.handle().must(),
                )
            } else {
                let subobject = &plan_view.record_children()[i];
                (
                    subobject.member.get(),
                    offset,
                    subobject.initializer.handle().must(),
                )
            };
            if child_init.get().replaces_value() {
                let field_idx = fields.emplace_back_index(FieldData::default)?;
                if !self.prepare_field(member, child_init, position, fields.at_mut(field_idx))? {
                    return Ok(false);
                }
                vector::push(
                    events,
                    RecordDataEvent {
                        index: row.index,
                        base: NO_INDEX,
                        field: field_idx,
                        enter: true,
                    },
                )?;
                vector::push(
                    events,
                    RecordDataEvent {
                        index: row.limit,
                        base: NO_INDEX,
                        field: field_idx,
                        enter: false,
                    },
                )?;
                continue;
            }
            let base = match member {
                None => position,
                Some(member) => position.wrapping_add(
                    self.lowering_
                        .member_offset(member.variable.get_as::<VariableEntity>().must(), 0)?,
                ),
            };
            if !self.point_events(child_init, row, base, fields, events)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

impl ProgramLowering<'_> {
    pub(super) fn delete_c_array_images(images: &mut NullableOwned<CArrayImages>) {
        images.reset(None);
    }

    fn append_c_initializer_repeat(
        value: &StaticData,
        count: u64,
        width: u64,
        out: &mut StaticData,
    ) -> Result<(), BadAlloc> {
        if value.items.is_empty() {
            Self::append_zero(count.wrapping_mul(width), out)?;
        } else {
            for _ in 0..count {
                for item in &value.items {
                    Self::append_item(item, out)?;
                }
            }
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub(super) fn c_initializer_size(
        &self,
        plan: GraphRef<'u, CInitializer>,
    ) -> Result<u64, SymbolFailure> {
        let extent = CInitializer::storage_extent(plan).unwrap_or(0);
        if extent != 0 {
            Ok(extent)
        } else {
            Ok(self.size_of(plan.get().r#type.get().must(), 0)?)
        }
    }

    #[inline(never)]
    pub(super) fn c_array_placements(
        &self,
        value: Option<&'u ConstValue>,
        offset: u64,
        out: &mut Placements,
    ) -> Result<bool, SymbolFailure> {
        let mut data = StaticData::default();
        let value_ref = value.must();
        let ty = value_ref.r#type().must();
        let c_array = value_ref.c_array().must();
        Ok(self.static_c_array(ty, Some(c_array), None, &mut data)?
            && CollectPlacements(
                &data,
                offset,
                self.size_of(ty, 0)?,
                self.program_.pointer_type().pointer_bytes() as u8,
                out,
            )?)
    }

    #[inline(never)]
    pub(super) fn static_c_initializer(
        &self,
        plan: GraphRef<'u, CInitializer>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        let plan_view = plan.get();
        if plan_view.projection != CInitializerProjection::None {
            return CStaticData::new(self).array(plan, out);
        }
        let ty = plan_view.r#type.get().must();
        if let Some(value) = plan_view.value.node()
            && plan_view.children.is_empty()
        {
            return self.static_element(ty, value, out);
        }
        if ty.kind != TypeKind::Array {
            if !plan_view.value.is_null() {
                return CStaticData::new(self).record(plan, out);
            }
            let mut next = 0;
            return self.static_aggregate(ty, None, &mut next, out, Some(plan), false);
        }
        self.static_c_array(ty, None, Some(plan), out)
    }

    #[inline(never)]
    pub(super) fn static_c_array(
        &self,
        ty: &'u Type,
        array: Option<&'u CArrayConstant>,
        plan_override: Option<GraphRef<'u, CInitializer>>,
        out: &mut StaticData,
    ) -> Result<bool, SymbolFailure> {
        if let Some(array_view) = array
            && array_view.has_layers()
        {
            return CStaticData::new(self).constant_array(ty, array_view, out);
        }
        let mut scratch = Vec::new();
        let mut units = StringCodeUnits::empty();
        let plan = array.map_or(plan_override, |a| a.initializer.handle());
        let prefix = array.and_then(|a| a.prefix.get());
        let patches = array.and_then(|a| a.patches.get());
        if let Some(plan) = plan.filter(|plan| !plan.get().value.is_null()) {
            let Some(literal) = CInitializerString(plan.get().value.node()) else {
                return Ok(false);
            };
            units = ReadStringCodeUnits(literal, &mut scratch, None)?;
            if !units.has_units() {
                return Ok(false);
            }
        }
        let element = ty.element_type().must();
        let stride = self.size_of(element, 0)?;

        let mut saved_items = PointerMap::new();
        let mut repeated: Vec<StaticData> = Vec::new();
        let mut next = 0u64;
        let fill = |next: &mut u64, limit, out: &mut StaticData| -> Result<bool, SymbolFailure> {
            if let Some(prefix) = prefix {
                let elements = prefix.published_elements().unwrap_or(&[]);
                while *next < limit && *next < elements.len() as u64 {
                    if !self.constant_data(element, &elements[*next as usize], out, 0)? {
                        return Ok(false);
                    }
                    *next += 1;
                }
            }
            while *next < limit && *next < units.size() as u64 {
                let item = DataItem {
                    kind: DataItemKind::Scalar,
                    r#type: self.storage_type(element)?,
                    constant: Constant {
                        kind: IrValueKind::Integer,
                        float_kind: IrKind::Void,
                        bits: integer_literal(units.unit(*next as usize) as i64),
                    },
                    address: 0,
                    amount: 0,
                };
                ProgramLowering::append_item(&item, out)?;
                *next += 1;
            }
            if *next < limit {
                ProgramLowering::append_zero((limit - *next).wrapping_mul(stride), out)?;
            }
            *next = limit;
            Ok(true)
        };
        let mut emit_source = |child: GraphRef<'u, CInitializer>,
                               count,
                               out: &mut StaticData|
         -> Result<bool, SymbolFailure> {
            if !child.get().repeat_value {
                return self.static_c_initializer(child, out);
            }
            let mut saved = saved_items.find(child.as_ptr().cast());
            if saved == PointerMap::kMissing {
                saved = repeated.len() as u32;
                vector::push(&mut repeated, StaticData::default())?;
                let sample = repeated.last_mut().must();
                if !self.static_c_initializer(child, sample)? {
                    return Ok(false);
                }
                if sample.items.iter().all(IsZeroItem) {
                    sample.items.clear();
                }
                saved_items.set(child.as_ptr().cast(), saved)?;
            }
            ProgramLowering::append_c_initializer_repeat(
                &repeated[saved as usize],
                count,
                stride,
                out,
            )?;
            Ok(true)
        };
        let entries = plan.map_or(&[][..], |plan| plan.get().array_children());
        let mut entry = 0;
        let mut emit_before =
            |next: &mut u64, end, out: &mut StaticData| -> Result<bool, SymbolFailure> {
                while entry < entries.len() && *next < end {
                    let child = &entries[entry];
                    if child.limit <= *next {
                        entry += 1;
                        continue;
                    }
                    if child.index >= end {
                        break;
                    }
                    let start = (*next).max(child.index);
                    let limit = end.min(child.limit);
                    if !fill(next, start, out)?
                        || !emit_source(child.initializer.handle().must(), limit - start, out)?
                    {
                        return Ok(false);
                    }
                    *next = limit;
                }
                fill(next, end, out)
            };
        let mut emit_patch = |first, limit, value: &'u ConstValue| -> Result<bool, SymbolFailure> {
            if !emit_before(&mut next, first, out)? {
                return Ok(false);
            }
            next = limit;
            if limit - first == 1 {
                return self.constant_data(element, value, out, 0);
            }
            let mut sample = StaticData::default();
            if !self.constant_data(element, value, &mut sample, 0)? {
                return Ok(false);
            }
            if sample.items.iter().all(IsZeroItem) {
                sample.items.clear();
            }
            ProgramLowering::append_c_initializer_repeat(&sample, limit - first, stride, out)?;
            Ok(true)
        };
        // Both passes walk storage order, including partial intersections.
        Ok(VisitCArrayPatches(patches, 0, ty.bound, &mut emit_patch)?
            && emit_before(&mut next, ty.bound, out)?)
    }
}
