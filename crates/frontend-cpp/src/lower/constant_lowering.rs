//! Source-order translation of dev/src/lower/constant_lowering.cpp.
#![forbid(unsafe_code)]
use super::analyzer_h::AnalyzerFailure;
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind,
    FunctionalCastExpr, LabelAddressExpr, LiteralExpr, MemberExpr, ParenExpr, UnaryExpr,
};
use super::ast_types_h::Initializer;
use super::constant_values_h::{ConstValue, kArrayPrefix, kArrayTailZero, kClassZero};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{ClassEntity, DataMember, EntityKind, VariableEntity};
use super::expression_facts_h::{kDirectCall, kOperatorCall, kUserConverted};
use super::function_records_h::FunctionEntity;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::{Constant, Literal, SymbolId};
use super::lowir_program_h::DataItem;
use super::lowir_types_h::{
    DataItemKind, Type as IrType, TypeKind as IrKind, ValueKind, float_rank, integer_bits,
};
use super::member_pointer_representation_cpp::AbiWordType;
use super::pointer_map_h::PointerMap;
use super::program_lowering_cpp::BaseRouteFailure;
use super::program_lowering_h::{
    EntryVariant, NullPiece, NullSpan, ProgramLowering, StaticBitByte, StaticBits, StaticData,
    UnitLowering,
};
use super::semantic_types_h::{Type, TypeKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::{MemberFunctionTag, cxx_abi, data_layout};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseView;
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::zeroed::zeroed;
use crate::compat::{BadAlloc, algorithm::lower_bound, stable_sort::stable_sort, vector};

#[inline(always)]
pub(super) fn zero_data_item() -> DataItem {
    DataItem {
        kind: DataItemKind::Scalar,
        r#type: IrType::scalar(IrKind::Void),
        constant: Constant {
            kind: ValueKind::None,
            float_kind: IrKind::Void,
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        amount: 0,
    }
}

#[inline(always)]
pub(super) fn zero_global() -> Global {
    Global {
        typed: false,
        r#type: IrType::scalar(IrKind::Void),
        init: GlobalInit::None,
        constant: Constant {
            kind: ValueKind::None,
            float_kind: IrKind::Void,
            bits: Literal { low: 0, high: 0 },
        },
        address: 0,
        addend: 0,
        first_item: 0,
        item_count: 0,
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn initialization_value(
        &self,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
    ) -> Result<Option<&'u ConstValue>, AnalyzerFailure> {
        let evaluated = crate::compat::cpp_try!(self.analyzer().evaluated_value(variable));
        if evaluated.is_some() {
            return Ok(evaluated);
        }
        if initializer.is_none() && variable.constructor.get().is_none_or(|c| c.trivial.get()) {
            return Ok(None);
        }
        self.analyzer()
            .constant_initialization(variable, initializer.map(RefNode::get))
    }

    pub fn demand_constructions_expr(
        &self,
        mut expr: Option<Node<'u, Expr>>,
        depth: u32,
    ) -> Result<(), SymbolFailure> {
        while let Some(node) = expr
            && node.kind == ExprKind::Paren
        {
            expr = Some(node.cast::<ParenExpr>().get().inner.get());
        }
        let Some(expr) = expr else {
            return Ok(());
        };
        if expr.facts.is_null() || depth > 256 {
            return Ok(());
        }
        let facts = expr.get().facts.get().must();
        if let Some(function) = facts.entity.get_as::<FunctionEntity>()
            && function.constructor.get()
            && !function.trivial.get()
        {
            crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
        }
        if let Some(conversion) = facts.conversion.borrow()
            && let Some(constructor) = conversion.constructor.borrow()
            && constructor.constructor.get()
            && !constructor.trivial.get()
        {
            crate::compat::cpp_try!(self.demand(constructor, EntryVariant::Complete));
        }
        match expr.kind {
            ExprKind::BracedInit => {
                let elements = expr.cast::<BracedInitList>().get().elements.as_nodes();
                for &element in elements {
                    crate::compat::cpp_try!(
                        self.demand_constructions_expr(element, depth.wrapping_add(1))
                    );
                }
            }
            ExprKind::FunctionalCast => {
                let cast = expr.cast::<FunctionalCastExpr>().get();
                let operands = if let Some(braced) = cast.braced.get() {
                    braced.get().elements.as_nodes()
                } else {
                    cast.arguments.as_nodes()
                };
                for &operand in operands {
                    crate::compat::cpp_try!(
                        self.demand_constructions_expr(operand, depth.wrapping_add(1))
                    );
                }
            }
            ExprKind::Cast => {
                crate::compat::cpp_try!(self.demand_constructions_expr(
                    expr.cast::<CastExpr>().get().operand.get(),
                    depth.wrapping_add(1),
                ))
            }
            _ => {}
        }
        Ok(())
    }

    #[inline(never)]
    pub fn demand_initializer_calls(
        &self,
        mut expr: Option<Node<'u, Expr>>,
        depth: u32,
    ) -> Result<(), SymbolFailure> {
        while let Some(node) = expr
            && node.kind == ExprKind::Paren
        {
            expr = Some(node.cast::<ParenExpr>().get().inner.get());
        }
        let Some(expr) = expr else {
            return Ok(());
        };
        if expr.facts.is_null() || depth > 256 {
            return Ok(());
        }
        let facts = expr.get().facts.get().must();
        if let Some(function) = facts.entity.get_as::<FunctionEntity>()
            && facts.flags() & (kDirectCall | kOperatorCall | kUserConverted) != 0
            && !function.trivial.get()
        {
            crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
        }
        let mut conversion = facts.conversion.borrow();
        while let Some(conv) = conversion {
            if let Some(constructor) = conv.constructor.borrow()
                && !constructor.trivial.get()
            {
                crate::compat::cpp_try!(self.demand(constructor, EntryVariant::Complete));
            }
            conversion = conv.after.borrow();
        }
        match expr.kind {
            ExprKind::Conditional => {
                let choice = expr.cast::<ConditionalExpr>().get();
                crate::compat::cpp_try!(
                    self.demand_initializer_calls(choice.condition.get(), depth.wrapping_add(1))
                );
                crate::compat::cpp_try!(
                    self.demand_initializer_calls(choice.then_expr.get(), depth.wrapping_add(1))
                );
                crate::compat::cpp_try!(
                    self.demand_initializer_calls(choice.else_expr.get(), depth.wrapping_add(1))
                );
            }
            ExprKind::Binary | ExprKind::Assign => {
                let binary = expr.cast::<BinaryExpr>().get();
                crate::compat::cpp_try!(
                    self.demand_initializer_calls(binary.left.get(), depth.wrapping_add(1))
                );
                crate::compat::cpp_try!(
                    self.demand_initializer_calls(binary.right.get(), depth.wrapping_add(1))
                );
            }
            ExprKind::Unary => {
                crate::compat::cpp_try!(self.demand_initializer_calls(
                    expr.cast::<UnaryExpr>().get().operand.get(),
                    depth.wrapping_add(1),
                ))
            }
            ExprKind::Cast => crate::compat::cpp_try!(self.demand_initializer_calls(
                expr.cast::<CastExpr>().get().operand.get(),
                depth.wrapping_add(1),
            )),
            ExprKind::Member => {
                crate::compat::cpp_try!(self.demand_initializer_calls(
                    expr.cast::<MemberExpr>().get().base.node(),
                    depth.wrapping_add(1),
                ))
            }
            ExprKind::Call => {
                let call = expr.cast::<CallExpr>().get();
                crate::compat::cpp_try!(
                    self.demand_initializer_calls(call.callee.node(), depth.wrapping_add(1))
                );
                for &argument in call.arguments.as_nodes() {
                    crate::compat::cpp_try!(
                        self.demand_initializer_calls(argument, depth.wrapping_add(1))
                    );
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn demand_constructions(
        &self,
        initializer: Option<RefNode<'u, Initializer>>,
    ) -> Result<(), SymbolFailure> {
        let Some(initializer) = initializer else {
            return Ok(());
        };
        let initializer = initializer.get();
        if let Some(expr) = initializer.expression.get() {
            crate::compat::cpp_try!(self.demand_constructions_expr(Some(expr), 0));
        }
        for &argument in initializer.arguments.as_nodes() {
            crate::compat::cpp_try!(self.demand_constructions_expr(argument, 0));
        }
        Ok(())
    }

    pub fn member_pointer_items(
        &self,
        value: &'u ConstValue,
        items: &mut [DataItem; 2],
        location: u32,
    ) -> Result<u32, SymbolFailure> {
        let member = value.address_entity().as_entity();
        let function = value.r#type().must().element_type().must().kind == TypeKind::Function;
        let abi_target = self.program_.target();
        let abi = cxx_abi(abi_target);
        let tagged_adjustment = abi.member_function_tag == MemberFunctionTag::Adjustment;
        let mut scalar = DataItem {
            kind: DataItemKind::Scalar,
            r#type: AbiWordType(abi_target),
            constant: IntegerItem(0),
            address: 0,
            amount: 0,
        };
        let Some(member) = member else {
            items[0] = scalar;
            items[1] = scalar;
            if !function {
                items[0].constant = IntegerItem(ProgramLowering::null_data_member() as u64);
            }
            return Ok(if function { 2 } else { 1 });
        };
        if !function {
            let variable = member.cast::<VariableEntity>().get();
            scalar.constant = IntegerItem(
                crate::compat::cpp_try!(self.member_home_offset(variable, location))
                    .wrapping_add(value.address_offset() as u64),
            );
            items[0] = scalar;
            return Ok(1);
        }
        let target = member.cast::<FunctionEntity>().get();
        items[0] = scalar;
        if target.is_virtual.get() {
            items[0].constant = IntegerItem(u64::from(!tagged_adjustment).wrapping_add(
                u64::from(target.vtable_slot()).wrapping_mul(u64::from(abi.word_bytes)),
            ));
        } else {
            crate::compat::cpp_try!(self.demand(target, EntryVariant::Complete));
            items[0].kind = DataItemKind::Address;
            items[0].r#type = self.program_.pointer_type();
            items[0].address = crate::compat::cpp_try!(self.function_symbol(target));
            items[0].amount = 0;
        }
        items[1] = scalar;
        items[1].constant = IntegerItem(if tagged_adjustment {
            (value.address_offset() as u64) << 1 | u64::from(target.is_virtual.get())
        } else {
            value.address_offset() as u64
        });
        Ok(2)
    }
}

pub(super) fn IntegerItem(bits: u64) -> Constant {
    Constant {
        kind: ValueKind::Integer,
        float_kind: IrKind::Void,
        bits: integer_literal(bits as i64),
    }
}
pub fn IntegralLiteral(r#type: Option<&Type>, bits: u64) -> Literal {
    let mut literal = integer_literal(bits as i64);
    let mut kind = IntegralKind::new(0, false, false, false);
    if r#type.is_some_and(|r#type| IntegralKindOf(r#type, &mut kind))
        && kind.bits > 64
        && !kind.is_signed
    {
        literal.high = 0;
    }
    literal
}

pub fn DataItemBytes(item: &DataItem, align: &mut u64, pointer_bytes: u8) -> u64 {
    *align = 1;
    if item.kind == DataItemKind::Zero {
        return item.amount as u64;
    }
    if item.has_address() || item.r#type.kind() == IrKind::Ptr {
        *align = item.placement_alignment(IrType::pointer(u32::from(pointer_bytes)));
        return u64::from(pointer_bytes);
    }
    if item.r#type.kind() == IrKind::Obj {
        *align = 1u64.wrapping_shl(item.r#type.align_log2() as u32);
        return item.r#type.bytes();
    }
    let bits = integer_bits(item.r#type.kind());
    let rank = float_rank(item.r#type.kind());
    let size = if bits != 0 {
        if bits <= 8 { 1 } else { (bits / 8) as u64 }
    } else if rank == 1 {
        4
    } else if rank == 2 {
        8
    } else {
        16
    };
    *align = size;
    size
}

#[inline(never)]
pub fn PreserveStaticOffsets(data: &mut StaticData, pointer_bytes: u8) -> Result<(), BadAlloc> {
    let mut offset = 0u64;
    let mut first = data.items.len();
    for i in 0..data.items.len() {
        let item = &mut data.items[i];
        let mut align = 1;
        let size = DataItemBytes(item, &mut align, pointer_bytes);
        if offset & align.wrapping_sub(1) != 0 {
            if item.has_address() {
                item.kind = DataItemKind::UnalignedAddress;
            } else if item.kind == DataItemKind::Scalar {
                first = i;
                break;
            }
        }
        offset = offset.wrapping_add(size);
    }
    if first == data.items.len() {
        return Ok(());
    }
    let mut items = Vec::new();
    crate::compat::cpp_try!(vector::assign_copy(&mut items, &data.items[..first]));
    crate::compat::cpp_try!(vector::reserve(
        &mut items,
        data.items.len().wrapping_add(16),
    ));
    for i in first..data.items.len() {
        let item = &data.items[i];
        let mut align = 1;
        let size = DataItemBytes(item, &mut align, pointer_bytes);
        if item.kind == DataItemKind::Scalar && offset & align.wrapping_sub(1) != 0 {
            let mut byte = DataItem {
                kind: DataItemKind::Scalar,
                r#type: IrType::scalar(IrKind::U8),
                constant: IntegerItem(0),
                address: 0,
                amount: 0,
            };
            let mut k = 0;
            while k < size {
                let word = if k < 8 {
                    item.constant.bits.low
                } else if k < 16 {
                    item.constant.bits.high
                } else {
                    0
                };
                byte.constant = IntegerItem((word >> ((k % 8) * 8)) & 255);
                crate::compat::cpp_try!(vector::push(&mut items, byte));
                k = k.wrapping_add(1);
            }
        } else {
            crate::compat::cpp_try!(vector::push(&mut items, *item));
            if item.has_address() && offset & align.wrapping_sub(1) != 0 {
                items.last_mut().must().kind = DataItemKind::UnalignedAddress;
            }
        }
        offset = offset.wrapping_add(size);
    }
    std::mem::swap(&mut data.items, &mut items);
    Ok(())
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn holds_data_member_pointer(&self, r#type: Option<&'u Type>) -> Result<bool, BadAlloc> {
        let mut r#type = r#type.must().canonical_type();
        while r#type.kind == TypeKind::Array {
            r#type = r#type.element_type().must();
        }
        let bare = r#type.unqualified_type();
        if bare.kind == TypeKind::MemberPointer {
            return Ok(bare.element_type().must().kind != TypeKind::Function);
        }
        let cls = if bare.kind == TypeKind::Class {
            ClassOfRef(bare)
        } else {
            None
        };
        let Some(cls) = cls.filter(|cls| cls.complete.get()) else {
            return Ok(false);
        };
        let known = self
            .data_member_pointer_classes_
            .find(ptr::from_ref(cls).cast());
        if known != PointerMap::kMissing {
            return Ok(known == 2);
        }
        let mut holds = false;
        let mut base = cls.bases.get();
        while let Some(edge) = base
            && !holds
        {
            holds =
                crate::compat::cpp_try!(self.holds_data_member_pointer(edge.entity().r#type.get()));
            base = edge.next.get();
        }
        let mut member = cls.members.get();
        while let Some(field) = member
            && !holds
        {
            let member_type = field.variable.get().must().r#type.get().must();
            holds = !field.bit_field.get()
                && !member_type.is_reference()
                && crate::compat::cpp_try!(self.holds_data_member_pointer(Some(member_type)));
            if cls.key.get() == TokenKind::KW_UNION {
                break;
            }
            member = field.next.get();
        }
        crate::compat::cpp_try!(
            self.data_member_pointer_classes_
                .set(ptr::from_ref(cls).cast(), if holds { 2 } else { 1 })
        );
        Ok(holds)
    }

    pub fn null_fill(
        &self,
        mut r#type: &'u Type,
        base: u64,
        lo: u64,
        hi: u64,
        complete: bool,
        out: &mut StaticData,
    ) -> Result<(), BaseRouteFailure> {
        if lo >= hi {
            return Ok(());
        }
        if !crate::compat::cpp_try!(self.holds_data_member_pointer(Some(r#type))) {
            return {
                crate::compat::cpp_try!(ProgramLowering::append_zero(hi.wrapping_sub(lo), out,));
                Ok(())
            };
        }
        r#type = r#type.canonical_type();
        if r#type.unqualified_type().kind == TypeKind::MemberPointer {
            let target = self.program_.target();
            if lo != base || hi != base.wrapping_add(u64::from(cxx_abi(target).word_bytes)) {
                return {
                    crate::compat::cpp_try!(
                        ProgramLowering::append_zero(hi.wrapping_sub(lo), out,)
                    );
                    Ok(())
                };
            }
            let null = DataItem {
                kind: DataItemKind::Scalar,
                r#type: AbiWordType(target),
                constant: IntegerItem(u64::MAX),
                address: 0,
                amount: 0,
            };
            crate::compat::cpp_try!(vector::push(&mut out.items, null));
            return Ok(());
        }
        if r#type.kind == TypeKind::Array {
            let element = r#type.element_type().must();
            let size = crate::compat::cpp_try!(self.size_of(element, 0));
            let mut i = lo.wrapping_sub(base) / size;
            let whole = hi.wrapping_sub(base) / size;
            if !lo.wrapping_sub(base).is_multiple_of(size) {
                let end = base.wrapping_add(i.wrapping_add(1).wrapping_mul(size));
                crate::compat::cpp_try!(self.null_fill(
                    element,
                    base.wrapping_add(i.wrapping_mul(size)),
                    lo,
                    if end < hi { end } else { hi },
                    true,
                    out,
                ));
                i = i.wrapping_add(1);
            }
            if i < whole {
                let at = base.wrapping_add(i.wrapping_mul(size));
                let first = out.items.len();
                crate::compat::cpp_try!(self.null_fill(
                    element,
                    at,
                    at,
                    at.wrapping_add(size),
                    true,
                    out,
                ));
                let last = out.items.len();
                crate::compat::cpp_try!(vector::reserve(
                    &mut out.items,
                    last.wrapping_add(
                        (last - first).wrapping_mul(whole.wrapping_sub(i).wrapping_sub(1) as usize),
                    ),
                ));
                let mut copy = i.wrapping_add(1);
                while copy < whole {
                    for k in first..last {
                        let item = out.items[k];
                        crate::compat::cpp_try!(vector::push(&mut out.items, item));
                    }
                    copy = copy.wrapping_add(1);
                }
                i = whole;
            }
            let at = base.wrapping_add(i.wrapping_mul(size));
            if at < hi {
                crate::compat::cpp_try!(self.null_fill(element, at, at, hi, true, out));
            }
            return Ok(());
        }
        let cls = ClassOfRef(r#type).must();
        let span = crate::compat::cpp_try!(self.null_pieces(cls, complete));
        let mut first = span.first;
        let mut count = span.count;
        while count > 0 {
            let half = count / 2;
            if self
                .null_piece_store_
                .at(first.wrapping_add(half) as usize)
                .reach
                <= lo.wrapping_sub(base)
            {
                first = first.wrapping_add(half).wrapping_add(1);
                count = count.wrapping_sub(half).wrapping_sub(1);
            } else {
                count = half;
            }
        }
        let mut at = lo;
        let mut k = first;
        while k < span.first.wrapping_add(span.count) {
            let piece = self.null_piece_store_.at(k as usize);
            let offset = base.wrapping_add(piece.offset);
            if offset >= hi {
                break;
            }
            let from = if offset > at { offset } else { at };
            let end = base.wrapping_add(piece.end);
            let to = if end < hi { end } else { hi };
            if from >= to {
                k = k.wrapping_add(1);
                continue;
            }
            crate::compat::cpp_try!(ProgramLowering::append_zero(from.wrapping_sub(at), out));
            crate::compat::cpp_try!(self.null_fill(
                piece.r#type,
                offset,
                from,
                to,
                piece.complete,
                out,
            ));
            at = to;
            k = k.wrapping_add(1);
        }
        crate::compat::cpp_try!(ProgramLowering::append_zero(hi.wrapping_sub(at), out,));
        Ok(())
    }

    pub fn null_pieces(
        &self,
        cls: &'u ClassEntity,
        complete: bool,
    ) -> Result<NullSpan, BaseRouteFailure> {
        let key = ptr::from_ref(cls)
            .cast::<u8>()
            .wrapping_add(usize::from(complete))
            .cast();
        let known = self.null_piece_spans_.find(key);
        if known != PointerMap::kMissing {
            return Ok(self.null_spans_.at(known as usize));
        }
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), 0));

        let first = self.null_piece_store_.len() as u32;
        let add = |offset: u64, r#type: &'u Type, whole: bool| -> Result<(), BaseRouteFailure> {
            if crate::compat::cpp_try!(self.holds_data_member_pointer(Some(r#type))) {
                let piece = NullPiece {
                    offset,
                    r#type,
                    complete: whole,
                    end: offset.wrapping_add(crate::compat::cpp_try!(self.size_of(r#type, 0))),
                    reach: 0,
                };
                crate::compat::cpp_try!(self.null_piece_store_.push(piece));
            }
            Ok(())
        };
        let mut next_edge = cls.bases.get();
        while let Some(edge) = next_edge {
            if !edge.is_virtual.get() {
                crate::compat::cpp_try!(add(
                    edge.offset.get(),
                    edge.entity().r#type.get().must(),
                    false,
                ));
            }
            next_edge = edge.next.get();
        }
        let mut next_member = cls.members.get();
        while let Some(member) = next_member {
            if !member.bit_field.get() {
                let variable = member.variable.get().must();
                let ty = variable.r#type.get().must();
                if !ty.is_reference() {
                    crate::compat::cpp_try!(add(member.offset.get() / 8, ty, true));
                }
            }
            if cls.key.get() == TokenKind::KW_UNION {
                break;
            }
            next_member = member.next.get();
        }
        if complete {
            for vb in VirtualBaseView(cls) {
                let edge = vb.base_record();
                crate::compat::cpp_try!(add(
                    edge.offset.get(),
                    edge.entity().r#type.get().must(),
                    false,
                ));
            }
        }
        {
            let mut store = Vec::new();
            self.null_piece_store_.swap(&mut store);
            stable_sort(&mut store[first as usize..], |a, b| a.offset < b.offset);
            self.null_piece_store_.swap(&mut store);
        }
        let mut reach = 0;
        for k in first as usize..self.null_piece_store_.len() {
            let end = self.null_piece_store_.at(k).end;
            reach = if end > reach { end } else { reach };
            self.null_piece_store_.update_at(k, |p| p.reach = reach);
        }
        let span = NullSpan {
            first,
            count: (self.null_piece_store_.len() as u32).wrapping_sub(first),
        };
        crate::compat::cpp_try!(
            self.null_piece_spans_
                .set(key, self.null_spans_.len() as u32)
        );
        crate::compat::cpp_try!(self.null_spans_.push(span));
        Ok(span)
    }

    #[inline(never)]
    pub fn null_member_pointers(
        &self,
        r#type: &'u Type,
        data: &mut StaticData,
    ) -> Result<(), BaseRouteFailure> {
        if !crate::compat::cpp_try!(self.holds_data_member_pointer(Some(r#type))) {
            return Ok(());
        }
        let mut zero = false;
        for item in &data.items {
            zero = zero || item.kind == DataItemKind::Zero;
        }
        if !zero {
            return Ok(());
        }
        let mut items = StaticData::default();
        crate::compat::cpp_try!(vector::reserve(
            &mut items.items,
            data.items.len().wrapping_add(8),
        ));
        let mut at = 0u64;
        for item in &data.items {
            let mut align = 1;
            let size = DataItemBytes(
                item,
                &mut align,
                self.program_.pointer_type().pointer_bytes() as u8,
            );
            if item.kind != DataItemKind::Zero {
                at = at.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1);
                crate::compat::cpp_try!(vector::push(&mut items.items, *item));
            } else {
                crate::compat::cpp_try!(self.null_fill(
                    r#type,
                    0,
                    at,
                    at.wrapping_add(size),
                    true,
                    &mut items,
                ));
            }
            at = at.wrapping_add(size);
        }
        std::mem::swap(&mut data.items, &mut items.items);
        Ok(())
    }
}

use super::constant_values_h::{
    ConstValueDraft, LaneVector, RootKind, ValueKind as ConstKind, kValueZeroed,
};
use super::integral_arithmetic_h::IsWideIntegral;
use super::lowir_literals_h::float_literal;
use super::lowir_program_h::Global;
use super::lowir_types_h::GlobalInit;
use super::program_lowering_h::{
    SoftFloat, SoftFloatOf, StaticPlacement, StaticValue, StaticValueKind,
};
use super::semantic_graph_h::ScopeKind;
use super::soft_float_lowering_cpp::SoftStaticValue;
use crate::compat::{byte_string::ByteString, decimal, long_double::LongDouble};
use std::ptr;
impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn constant_item(
        &self,
        ty: Option<&'u Type>,
        value: &ConstValueDraft<'u>,
        item: &mut DataItem,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        *item = zero_data_item();
        let declared = ty.must();
        item.r#type = if declared.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.storage_type(declared))
        };
        if value.flags & kValueZeroed != 0
            && value.kind == ConstKind::Floating
            && item.r#type.is_float()
        {
            item.kind = DataItemKind::Scalar;
            item.constant.kind = ValueKind::Float;
            item.constant.float_kind = item.r#type.kind();
            item.constant.bits = crate::compat::cpp_try!(float_literal(
                item.r#type.kind(),
                LongDouble::from_unsigned(0)
            ));
            return Ok(true);
        }
        if (value.flags & kValueZeroed != 0
            && (value.kind != ConstKind::Integer || !item.r#type.is_integer()))
            || value.kind == ConstKind::Indeterminate
        {
            item.kind = DataItemKind::Zero;
            item.amount = crate::compat::cpp_try!(self.size_of(declared, location)) as i64;
            return Ok(true);
        }
        match value.kind {
            ConstKind::Integer => {
                item.kind = DataItemKind::Scalar;
                item.constant = IntegerItem(value.bits());
                item.constant.bits = IntegralLiteral(Some(declared), value.bits());
                if IsWideIntegral(declared) {
                    item.constant.bits.high = value.high_bits();
                }
                Ok(item.r#type.is_integer())
            }
            ConstKind::Binary128 => {
                item.kind = DataItemKind::Scalar;
                item.r#type = IrType::scalar(IrKind::I128);
                item.constant = IntegerItem(value.bits());
                item.constant.bits.high = value.high_bits();
                Ok(true)
            }
            ConstKind::Floating => {
                item.kind = DataItemKind::Scalar;
                if SoftFloatOf(declared) == SoftFloat::BFloat {
                    let mut floating: StaticValue<'u> = zeroed();
                    floating.kind = StaticValueKind::Floating;
                    floating.floating = value.floating();
                    let mut encoded: StaticValue<'u> = zeroed();
                    item.r#type = IrType::scalar(IrKind::U16);
                    item.constant = IntegerItem(0);
                    if !crate::compat::cpp_try!(SoftStaticValue(
                        &floating,
                        None,
                        SoftFloat::BFloat,
                        &mut encoded,
                    )) {
                        return Ok(false);
                    }
                    item.constant = IntegerItem(encoded.bits);
                    return Ok(true);
                }
                item.constant.kind = ValueKind::Float;
                item.constant.float_kind = item.r#type.kind();
                item.constant.bits = crate::compat::cpp_try!(float_literal(
                    item.r#type.kind(),
                    value.floating().value
                ));
                Ok(item.r#type.is_float())
            }
            ConstKind::Pointer => {
                match value.root {
                    RootKind::Null => {
                        item.kind = DataItemKind::Zero;
                        item.amount = i64::from(data_layout(self.program_.target()).pointer_bytes);
                        return Ok(true);
                    }
                    RootKind::Variable => {
                        let variable = value
                            .address_entity()
                            .as_entity()
                            .must()
                            .cast::<VariableEntity>()
                            .get();
                        if variable.is_thread_local().get() {
                            return Ok(false);
                        }
                        if variable.is_static.get()
                            && variable.base.owner.get().is_some_and(|owner| {
                                matches!(owner.kind, ScopeKind::Block | ScopeKind::Function)
                            })
                        {
                            let local = self
                                .local_static_index_
                                .find(ptr::from_ref(variable).cast());
                            if local == PointerMap::kMissing {
                                return Ok(false);
                            }
                            item.address = self.local_statics_.at(local as usize).symbol;
                        } else {
                            item.address = crate::compat::cpp_try!(self.variable_symbol(variable));
                        }
                    }
                    RootKind::Literal => {
                        item.address = crate::compat::cpp_try!(
                            self.string_literal(
                                value
                                    .address_entity()
                                    .as_expr()
                                    .must()
                                    .cast::<LiteralExpr>(),
                                None,
                            )
                        );
                    }
                    RootKind::CompoundLiteral => {
                        item.address = self.compound_literal(
                            value
                                .address_entity()
                                .as_expr()
                                .must()
                                .cast::<FunctionalCastExpr>(),
                        )?;
                    }
                    RootKind::LabelAddress => {
                        item.address = self.code_label(
                            value
                                .address_entity()
                                .as_expr()
                                .must()
                                .cast::<LabelAddressExpr>(),
                        )?;
                    }
                    RootKind::Temporary => {
                        item.address = crate::compat::cpp_try!(
                            self.constant_temporary(value.address_entity().as_temp(), location)
                        );
                        if item.address == super::lowir_instruction_h::kNoId {
                            return Ok(false);
                        }
                    }
                    RootKind::Function => {
                        let function = value
                            .address_entity()
                            .as_entity()
                            .must()
                            .cast::<FunctionEntity>()
                            .get();
                        crate::compat::cpp_try!(self.demand(function, EntryVariant::Complete));
                        item.address = crate::compat::cpp_try!(self.function_symbol(function));
                    }
                    RootKind::TypeInfo => {
                        item.address = crate::compat::cpp_try!(
                            self.type_information(value.address_entity().as_type().must())
                        );
                    }
                    _ => return Ok(false),
                }
                item.kind = DataItemKind::Address;
                item.r#type = self.program_.pointer_type();
                item.amount = value.address_offset();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    #[inline(never)]
    pub fn place_tables(
        &self,
        cls: &'u ClassEntity,
        offset: u64,
        out: &mut Vec<StaticPlacement>,
    ) -> Result<(), SymbolFailure> {
        crate::compat::cpp_try!(self.vtable_symbol(cls));
        let group = cls.virtuals.get().must().group.get();
        let offsets = if group.is_some() {
            Some(crate::compat::cpp_try!(self.segment_offsets(cls)))
        } else {
            None
        };
        let count = group.map_or(1, |group| group.segments_slice().len() as u32);
        for i in 0..count {
            if i != 0 && group.must().segments_slice()[i as usize].shared {
                continue;
            }
            let address = crate::compat::cpp_try!(self.table_address(cls, i));
            let mut table = zero_data_item();
            table.kind = DataItemKind::Address;
            table.r#type = self.program_.pointer_type();
            table.address = address.symbol;
            table.amount = address.addend;
            crate::compat::cpp_try!(vector::push(
                out,
                StaticPlacement {
                    offset: offset.wrapping_add(if i != 0 {
                        self.segment_offsets_.at(offsets.must() + i as usize)
                    } else {
                        0
                    }),
                    size: u64::from(data_layout(self.program_.target()).pointer_bytes),
                    item: table,
                },
            ));
        }
        Ok(())
    }

    pub fn constant_placements(
        &self,
        (ty, value): (&'u Type, &'u ConstValue),
        offset: u64,
        (out, bits): (&mut Vec<StaticPlacement>, &mut StaticBits),
        location: u32,
        depth: u32,
        table_placed: bool,
    ) -> Result<bool, SymbolFailure> {
        if depth > 256 {
            return Ok(false);
        }
        let element =
            |index: u32| -> &'u ConstValue { &value.published_elements().must()[index as usize] };
        if ty.kind == TypeKind::Array {
            if value.kind() == ConstKind::CArrayInitializer {
                return self.c_array_placements(Some(value), offset, out);
            }
            let count = u64::from(value.count());
            if value.kind() != ConstKind::Array
                || count > ty.bound
                || (count < ty.bound
                    && (value.flags() & kArrayPrefix == 0 || value.flags() & kArrayTailZero == 0))
            {
                return Ok(false);
            }
            let elem_ty = ty.element_type().must();
            let size = crate::compat::cpp_try!(self.size_of(elem_ty, location));
            for i in 0..value.count() {
                if !crate::compat::cpp_try!(self.constant_placements(
                    (elem_ty, element(i)),
                    offset.wrapping_add(u64::from(i).wrapping_mul(size)),
                    (out, bits),
                    location,
                    depth.wrapping_add(1),
                    false,
                )) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        let cls = if ty.is_reference() {
            None
        } else {
            ClassOfRef(ty)
        };
        if !ty.is_reference() && ty.unqualified_type().kind == TypeKind::Complex {
            if value.kind() != ConstKind::Array || value.count() != 2 {
                return Ok(value.kind() == ConstKind::Indeterminate);
            }
            let part = ty.unqualified_type().element_type().must();
            let size = crate::compat::cpp_try!(self.size_of(part, location));
            return Ok(crate::compat::cpp_try!(self.constant_placements(
                (part, element(0)),
                offset,
                (out, bits),
                location,
                depth.wrapping_add(1),
                false,
            )) && crate::compat::cpp_try!(self.constant_placements(
                (part, element(1)),
                offset.wrapping_add(size),
                (out, bits),
                location,
                depth.wrapping_add(1),
                false,
            )));
        }
        if !ty.is_reference() && LaneVector(ty) && value.kind() == ConstKind::Array {
            let lane = ty.unqualified_type().element_type().must();
            let size = crate::compat::cpp_try!(self.size_of(lane, location));
            if u64::from(value.count()) != ty.unqualified_type().bound {
                return Ok(false);
            }
            for i in 0..value.count() {
                if !crate::compat::cpp_try!(self.constant_placements(
                    (lane, element(i)),
                    offset.wrapping_add(u64::from(i).wrapping_mul(size)),
                    (out, bits),
                    location,
                    depth.wrapping_add(1),
                    false,
                )) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if value.kind() == ConstKind::MemberPointer {
            let mut items = [zero_data_item(); 2];
            let count =
                crate::compat::cpp_try!(self.member_pointer_items(value, &mut items, location));
            for i in 0..count {
                crate::compat::cpp_try!(vector::push(
                    out,
                    StaticPlacement {
                        offset: offset.wrapping_add(
                            u64::from(cxx_abi(self.program_.target()).word_bytes) * u64::from(i),
                        ),
                        size: u64::from(cxx_abi(self.program_.target()).word_bytes),
                        item: items[i as usize],
                    },
                ));
            }
            return Ok(true);
        }
        let Some(cls) = cls else {
            let mut item = zero_data_item();
            if !crate::compat::cpp_try!(self.constant_item(
                Some(ty),
                &value.to_draft(),
                &mut item,
                location,
            )) {
                return Ok(false);
            }
            if item.kind != DataItemKind::Zero {
                let size = if ty.is_reference() {
                    u64::from(data_layout(self.program_.target()).pointer_bytes)
                } else {
                    crate::compat::cpp_try!(self.size_of(ty, location))
                };
                crate::compat::cpp_try!(vector::push(out, StaticPlacement { offset, size, item }));
            }
            return Ok(true);
        };
        if value.kind() != ConstKind::Class {
            return Ok(value.kind() == ConstKind::Indeterminate);
        }
        if value.flags() & kClassZero != 0 {
            return Ok(true);
        }
        crate::compat::cpp_try!(self.size_of(cls.base.r#type.get().must(), location));
        if cls.polymorphic.get() {
            if cls.virtuals.is_null() {
                return Ok(false);
            }
            if !table_placed {
                crate::compat::cpp_try!(self.place_tables(cls, offset, out));
            }
        }
        let mut index = 0u32;
        let mut next_base = cls.bases.get();
        while let Some(base) = next_base {
            if base.is_virtual.get() {
                return Ok(false);
            }
            let base_class = base.class();
            let primary = cls.polymorphic.get()
                && base_class.polymorphic.get()
                && (base.offset.get() == 0 || cls.virtuals.get().must().group.get().is_some());
            if !crate::compat::cpp_try!(self.constant_placements(
                (base_class.base.r#type.get().must(), element(index)),
                offset.wrapping_add(base.offset.get()),
                (out, bits),
                location,
                depth.wrapping_add(1),
                primary,
            )) {
                return Ok(false);
            }
            next_base = base.next.get();
            index = index.wrapping_add(1);
        }
        let is_union = cls.key.get() == TokenKind::KW_UNION;
        let mut next_member = cls.members.get();
        while let Some(member) = next_member {
            let entity = member.variable.get().must();
            if entity.kind() != EntityKind::Variable
                || (member.bit_field.get() && entity.name.is_null())
            {
                next_member = member.next.get();
                continue;
            }
            if is_union && value.extra() != member.ordinal.get().wrapping_add(1) {
                next_member = member.next.get();
                continue;
            }
            let variable = member.variable.get_as::<VariableEntity>().must();
            let element = element(index.wrapping_add(member.ordinal.get()));
            if member.bit_field.get() {
                if element.kind() != ConstKind::Integer {
                    next_member = member.next.get();
                    continue;
                }
                if !crate::compat::cpp_try!(self.place_constant_bit_field(
                    member,
                    variable,
                    element,
                    offset,
                    (out, bits),
                    location
                )) {
                    return Ok(false);
                }
                next_member = member.next.get();
                continue;
            }
            let at = offset.wrapping_add(crate::compat::cpp_try!(
                self.member_offset(variable, location)
            ));
            if !crate::compat::cpp_try!(self.constant_placements(
                (variable.base.r#type.get().must(), element),
                at,
                (out, bits),
                location,
                depth.wrapping_add(1),
                false,
            )) {
                return Ok(false);
            }
            next_member = member.next.get();
        }
        Ok(true)
    }

    fn place_constant_bit_field(
        &self,
        member: &'u DataMember,
        variable: &'u VariableEntity,
        element: &'u ConstValue,
        offset: u64,
        (out, bits): (&mut Vec<StaticPlacement>, &mut StaticBits),
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        let bit = offset.wrapping_mul(8).wrapping_add(crate::compat::cpp_try!(
            self.member_bit_offset(variable, location)
        ));
        let width = member.width.get().min(128);
        let mut k = 0;
        while k < width {
            let byte = bit.wrapping_add(k) / 8;
            if byte >= bits.size {
                return Ok(false);
            }
            let shift = bit.wrapping_add(k) % 8;
            let count = (8 - shift).min(width - k);
            let mut word = if k < 64 {
                element.bits() >> k
            } else {
                element.high_bits() >> (k - 64)
            };
            if k < 64 && count > 64 - k {
                word |= element.high_bits() << (64 - k);
            }
            let set = ((word & ((1u64 << count) - 1)) << shift) as u8;
            k += count;
            if set == 0 {
                continue;
            }
            if let Some(last) = bits.bytes.last_mut().filter(|last| last.offset == byte) {
                last.value |= set;
            } else {
                crate::compat::cpp_try!(vector::push(
                    &mut bits.bytes,
                    StaticBitByte {
                        offset: byte,
                        value: set,
                    },
                ));
            }
        }
        if member.unit_shared.get() || member.unit_split.get() != 0 || member.unit_bytes.get() > 8 {
            let end = bit
                .wrapping_add(member.width.get().min(128))
                .wrapping_add(7)
                / 8;
            for byte in bit / 8..end {
                let mut item = zero_data_item();
                item.kind = DataItemKind::Scalar;
                item.r#type = IrType::scalar(IrKind::U8);
                item.amount = -1;
                crate::compat::cpp_try!(vector::push(
                    out,
                    StaticPlacement {
                        offset: byte,
                        size: 1,
                        item,
                    },
                ));
            }
            return Ok(true);
        }
        let mut unit = zero_data_item();
        unit.kind = DataItemKind::Scalar;
        unit.r#type = IrType::scalar(if member.unit_bytes.get() == 1 {
            IrKind::U8
        } else if member.unit_bytes.get() == 2 {
            IrKind::U16
        } else if member.unit_bytes.get() == 4 {
            IrKind::U32
        } else {
            IrKind::I64
        });
        unit.amount = -1;
        crate::compat::cpp_try!(vector::push(
            out,
            StaticPlacement {
                offset: offset.wrapping_add(member.unit_offset.get()),
                size: u64::from(member.unit_bytes.get()),
                item: unit,
            },
        ));

        Ok(true)
    }

    pub fn scalar_array_data(
        &self,
        ty: &'u Type,
        value: &'u ConstValue,
        out: &mut StaticData,
        location: u32,
        depth: u32,
    ) -> Result<bool, SymbolFailure> {
        if value.kind() == ConstKind::MemberPointer {
            let mut items = [zero_data_item(); 2];
            let count =
                crate::compat::cpp_try!(self.member_pointer_items(value, &mut items, location));
            for i in 0..count {
                crate::compat::cpp_try!(ProgramLowering::append_item(&items[i as usize], out));
            }
            return Ok(true);
        }
        if ty.kind != TypeKind::Array
            && (ty.unqualified_type().kind == TypeKind::Complex || LaneVector(ty))
            && value.kind() == ConstKind::Array
        {
            let part = ty.unqualified_type().element_type().must();
            let count = if ty.unqualified_type().kind == TypeKind::Complex {
                2
            } else {
                ty.unqualified_type().bound
            };
            if u64::from(value.count()) != count {
                return Ok(false);
            }
            let elements = value.published_elements().must();
            for elem in elements {
                if !crate::compat::cpp_try!(self.scalar_array_data(
                    part,
                    elem,
                    out,
                    location,
                    depth.wrapping_add(1),
                )) {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if ty.kind != TypeKind::Array {
            let mut item = zero_data_item();
            if !crate::compat::cpp_try!(self.constant_item(
                Some(ty),
                &value.to_draft(),
                &mut item,
                location,
            )) {
                return Ok(false);
            }
            crate::compat::cpp_try!(ProgramLowering::append_item(&item, out));
            return Ok(true);
        }
        if value.kind() == ConstKind::CArrayInitializer {
            return self.static_c_array(ty, Some(value.c_array().must()), None, out);
        }
        let prefix = value.flags() & kArrayPrefix != 0;
        let count = u64::from(value.count());
        if value.kind() != ConstKind::Array
            || count > ty.bound
            || (count != ty.bound && (!prefix || value.flags() & kArrayTailZero == 0))
            || depth > 256
        {
            return Ok(false);
        }
        let elem_ty = ty.element_type().must();
        let elements = value.published_elements().must();
        for elem in elements {
            if !crate::compat::cpp_try!(self.scalar_array_data(
                elem_ty,
                elem,
                out,
                location,
                depth.wrapping_add(1),
            )) {
                return Ok(false);
            }
        }
        if prefix && count < ty.bound {
            let size = crate::compat::cpp_try!(self.size_of(elem_ty, location));
            crate::compat::cpp_try!(ProgramLowering::append_zero(
                (ty.bound - count).wrapping_mul(size),
                out,
            ));
        }
        Ok(true)
    }

    #[inline(never)]
    pub fn constant_data(
        &self,
        ty: &'u Type,
        value: &'u ConstValue,
        out: &mut StaticData,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        let mut element = ty;
        while element.kind == TypeKind::Array {
            element = element.element_type().must();
        }
        if ty.kind == TypeKind::Array && !element.is_reference() && ClassOfRef(element).is_none() {
            let result =
                crate::compat::cpp_try!(self.scalar_array_data(ty, value, out, location, 0));
            if result && value.flags() & kArrayPrefix != 0 {
                crate::compat::cpp_try!(self.null_member_pointers(ty, out));
            }
            return Ok(result);
        }
        let size = crate::compat::cpp_try!(self.size_of(ty, location));
        let mut placements = Vec::new();
        let mut bits = StaticBits {
            size,
            bytes: Vec::new(),
        };
        if !crate::compat::cpp_try!(self.constant_placements(
            (ty, value),
            0,
            (&mut placements, &mut bits),
            location,
            0,
            false,
        )) {
            return Ok(false);
        }
        stable_sort(&mut placements, |a, b| a.offset < b.offset);
        stable_sort(&mut bits.bytes, |a, b| a.offset < b.offset);
        let mut position = 0;
        for placement in &mut placements {
            let bit_byte =
                placement.item.kind == DataItemKind::Scalar && placement.item.amount == -1;
            if placement.offset < position {
                if bit_byte {
                    continue;
                }
                return Ok(false);
            }
            if bit_byte {
                let mut unit = 0u64;
                let first = lower_bound(&bits.bytes, &placement.offset, &|byte, offset| {
                    byte.offset < *offset
                });
                for byte in &bits.bytes[first..] {
                    if byte.offset >= placement.offset.wrapping_add(placement.size) {
                        break;
                    }
                    unit |= u64::from(byte.value) << (8 * (byte.offset - placement.offset));
                }
                placement.item.amount = 0;
                placement.item.constant = IntegerItem(unit);
            }
            crate::compat::cpp_try!(ProgramLowering::append_zero(
                placement.offset.wrapping_sub(position),
                out,
            ));
            crate::compat::cpp_try!(ProgramLowering::append_item(&placement.item, out));
            position = placement.offset.wrapping_add(placement.size);
        }
        if size > position {
            crate::compat::cpp_try!(ProgramLowering::append_zero(size - position, out));
        }
        crate::compat::cpp_try!(self.null_member_pointers(ty, out));
        Ok(true)
    }

    #[inline(never)]
    pub fn constant_temporary(
        &self,
        temporary: Option<&'u ConstValue>,
        location: u32,
    ) -> Result<SymbolId, SymbolFailure> {
        let temporary = temporary.must();
        let key = ptr::from_ref(temporary).cast();
        let found = self.constant_temporaries_.find(key);
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        self.static_temporaries_
            .set(self.static_temporaries_.get().wrapping_add(1));
        let mut spelling =
            crate::compat::cpp_try!(decimal::unsigned(self.static_temporaries_.get() as u64));
        crate::compat::cpp_try!(spelling.insert_prefix(b"__ref_tmp__"));
        let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
        drop(spelling);
        crate::compat::cpp_try!(self.constant_temporaries_.set(key, symbol));
        let unavailable = || -> Result<SymbolId, SymbolFailure> {
            crate::compat::cpp_try!(self.constant_temporaries_.set(key, PointerMap::kMissing));
            Ok(super::lowir_instruction_h::kNoId)
        };
        let ty = temporary.r#type().must();
        let mut global = zero_global();
        if ty.kind == TypeKind::Array || ty.unqualified_type().kind == TypeKind::Class {
            let mut data = StaticData::default();
            if !crate::compat::cpp_try!(self.constant_data(ty, temporary, &mut data, location)) {
                return unavailable();
            }
            crate::compat::cpp_try!(PreserveStaticOffsets(
                &mut data,
                self.program_.pointer_type().pointer_bytes() as u8
            ));
            global.init = GlobalInit::Data;
            global.first_item = self.program_.data_items_len() as u32;
            global.item_count = data.items.len() as u32;
            crate::compat::cpp_try!(self.program_.insert_data_items(&data.items));
        } else {
            global.typed = true;
            global.r#type = crate::compat::cpp_try!(self.storage_type(ty));
            if !crate::compat::cpp_try!(self.constant_global(ty, temporary, &mut global, location))
            {
                return unavailable();
            }
        }
        let alignment = crate::compat::cpp_try!(self.alignment_of(ty, location));
        let size = crate::compat::cpp_try!(self.size_of(ty, location));
        crate::compat::cpp_try!(self.state_storage_type(&mut global, size, alignment));
        crate::compat::cpp_try!(self.program_.declare_global(
            symbol,
            super::lowir_program_h::SymbolKind::GlobalDefinition,
            &global,
        ));
        self.program_
            .set_symbol_binding(symbol as usize, super::ir_symbol_model_h::SBM_INTERNAL);
        if crate::compat::cpp_try!(self.readonly_object(ty)) {
            self.program_
                .set_symbol_storage(symbol as usize, super::ir_symbol_model_h::GSM_READONLY);
        }
        crate::compat::cpp_try!(self.name_temporary(symbol));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .globals
                .set(self.counters_.globals.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.globals.get();
                counter.pre_increment();
                self.counters_.globals.set(counter);
            }
        }
        Ok(symbol)
    }

    pub fn constant_global(
        &self,
        ty: &'u Type,
        value: &'u ConstValue,
        global: &mut Global,
        location: u32,
    ) -> Result<bool, SymbolFailure> {
        let mut item = zero_data_item();
        if !crate::compat::cpp_try!(self.constant_item(
            Some(ty),
            &value.to_draft(),
            &mut item,
            location,
        )) {
            return Ok(false);
        }
        match item.kind {
            DataItemKind::Scalar => {
                global.init = GlobalInit::Constant;
                global.constant = item.constant;
                if SoftFloatOf(ty) != SoftFloat::None {
                    global.r#type = item.r#type;
                }
                Ok(true)
            }
            DataItemKind::Address | DataItemKind::UnalignedAddress => {
                global.init = GlobalInit::Address;
                global.address = item.address;
                global.addend = item.amount;
                Ok(true)
            }
            _ => {
                if value.kind() == ConstKind::Pointer && value.root() == RootKind::Null {
                    global.init = GlobalInit::Constant;
                    global.constant = IntegerItem(0);
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }
}
