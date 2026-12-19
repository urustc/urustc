use super::aggregates_h::{
    InitializesSubaggregate, IsAggregateClass, IsSubaggregate, LaneList, ListUnionMemberRef,
};
use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, CallExpr, CastExpr, ConditionalExpr, Expr, ExprKind,
    FunctionalCastExpr, LiteralExpr, MemberExpr, NewExpr, SelectionExpr, SubscriptExpr, UnaryExpr,
};
use super::ast_types_h::InitializerKind;
use super::binding_records_h::BindingAlias;
use super::c_initializer_h::CInitializerOf;
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{ClassEntity, DataMember, Entity, EntityKind, VariableEntity};
use super::expression_facts_h::{kAnonymousMember, kBitField, kImplicitThis, kInitializerList};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    AddressPath, AddressPathRoot, AsmOutputCapture, AsmOutputCase, BaseAccess, BitField,
    BitFieldUpdate, BitFieldUpdateKind, Cleanup, ConversionContext, ElementCount, FunctionLowering,
    OverlapScope, PathStep, PathStepKind, Place, RValue, ThrowScanItem,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::ir_symbol_model_h::{IPK_ARRAY_ELEMENT, IPK_NONE};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::{Literal, SlotId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ConvertOp, Opcode, Type as IrType, TypeKind as IrKind, ValueKind, integer_bits,
};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{
    EntryVariant, LoweringError, MovedField, ProgramLowering, UnitLowering, kMovedFields,
};
use super::semantic_types_h::{Type, TypeKind as SK, kAtomic, kVolatile};
use super::string_literals_h::{IsCharacterArrayElement, ReadStringCodeUnits};
use super::symbol_lowering_cpp::SymbolFailure;
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node, OptChild};
use crate::compat::vector;
use crate::compat::{BadAlloc, cpp_try};
use std::ptr;

#[derive(Clone, Copy)]
enum InitListSource<'u> {
    None,
    List(Node<'u, BracedInitList>),
    Single(Option<Node<'u, Expr>>),
}

impl<'u> InitListSource<'u> {
    #[inline(always)]
    fn from_list(list: Option<Node<'u, BracedInitList>>) -> Self {
        match list {
            Some(list) => Self::List(list),
            None => Self::None,
        }
    }

    #[inline(always)]
    fn as_list(self) -> Option<Node<'u, BracedInitList>> {
        match self {
            Self::List(list) => Some(list),
            Self::None | Self::Single(_) => None,
        }
    }

    #[inline(always)]
    fn len(self) -> u32 {
        match self {
            Self::None => 0,
            Self::List(list) => list.get().elements.len(),
            Self::Single(_) => 1,
        }
    }

    #[inline(always)]
    fn get(self, index: u32) -> Option<Node<'u, Expr>> {
        match self {
            Self::None => None,
            Self::List(list) => list.get().elements.get(index).and_then(OptChild::get),
            Self::Single(element) => {
                if index == 0 {
                    element
                } else {
                    None
                }
            }
        }
    }
}

fn BitFieldInitializer<'a>(element: Node<'a, Expr>) -> Option<Node<'a, Expr>> {
    if let Some(inner) = element.downcast::<BracedInitList>() {
        let inner = inner.get();
        if inner.elements.empty() {
            return None;
        }
        return inner.elements.get(0).must().get();
    }
    Some(element)
}

fn IsSignedType(ty: &Type) -> bool {
    let unqualified = ty.unqualified_type();
    if let Some(entity) = unqualified.enum_entity()
        && !entity.fixed.get()
    {
        return entity.negative.get();
    }
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(ty, &mut kind) && kind.is_signed && kind.bits > 1
}

fn Ones(width: u32) -> u64 {
    if width >= 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    }
}

fn FieldMask(unit: IrType, width: u32, shift: u32, clear: bool) -> Literal {
    let bits = integer_bits(unit.kind());
    if bits <= 64 {
        let mask = Ones(width) << shift;
        return integer_literal((if clear { !mask & Ones(bits) } else { mask }) as i64);
    }
    let mut low = Ones(width);
    let mut high = if width <= 64 { 0 } else { Ones(width - 64) };
    if shift >= 64 {
        high = low << (shift - 64);
        low = 0;
    } else if shift != 0 {
        high = (high << shift) | (low >> (64 - shift));
        low <<= shift;
    }
    Literal {
        low: if clear { !low } else { low },
        high: if clear { !high } else { high },
    }
}

fn VectorLanes<'a>(ty: &Type, element: Option<Node<'a, Expr>>) -> Option<Node<'a, BracedInitList>> {
    let list = element?.downcast::<BracedInitList>()?;
    if LaneList(ty, Some(list)) {
        Some(list)
    } else {
        None
    }
}

fn SplitPieces(bytes: u32, offsets: &mut [u32; 4], widths: &mut [u32; 4]) -> u32 {
    let mut count = 0;
    let mut at = 0;
    while at < bytes {
        let mut width = 8;
        while width > bytes - at {
            width /= 2;
        }
        offsets[count as usize] = at;
        widths[count as usize] = width;
        at += width;
        count += 1;
    }
    count
}

fn PieceType(width: u32) -> IrType {
    IrType::scalar(if width == 1 {
        IrKind::U8
    } else if width == 2 {
        IrKind::U16
    } else if width == 4 {
        IrKind::U32
    } else {
        IrKind::I64
    })
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn bit_field(
        &self,
        variable: &'u VariableEntity,
        location: u32,
    ) -> Result<BitField<'u>, EmissionFailure> {
        let member = variable.data_member.get().must();
        let mut field: BitField<'u> = crate::compat::zeroed::zeroed();
        field.variable = Some(variable);
        let declared = variable.base.r#type.get().must().unqualified_type();
        field.declared = crate::compat::cpp_try!(self.lowering_.storage_type(declared));
        let declared_bits = integer_bits(field.declared.kind());
        let bit = crate::compat::cpp_try!(self.lowering_.member_bit_offset(variable, location));
        field.unit_offset = member.unit_offset.get();
        field.shift = bit.wrapping_sub(member.unit_offset.get().wrapping_mul(8)) as u32;
        field.width = member.width.get().min(declared_bits as u64) as u32;
        field.is_signed = IsSignedType(declared);
        field.shared = member.unit_shared.get();
        field.split = member.unit_split.get() as u32;
        let access = if declared_bits < 32
            || (!field.is_signed && declared_bits == 32 && field.width < 32)
        {
            IrType::scalar(IrKind::I32)
        } else {
            field.declared
        };
        let unit_bits = (member.unit_bytes.get() as u32).wrapping_mul(8);
        let access_bits = integer_bits(access.kind());
        if field.split != 0 {
            field.unit = IrType::scalar(if field.split > 8 {
                IrKind::I128
            } else {
                IrKind::I64
            });
        } else if unit_bits == 0 || unit_bits == declared_bits {
            field.unit = if declared_bits == access_bits {
                access
            } else {
                field.declared
            };
        } else if unit_bits == access_bits {
            field.unit = access;
        } else {
            let signed = [
                IrKind::I8,
                IrKind::I16,
                IrKind::I32,
                IrKind::I64,
                IrKind::I128,
            ];
            let unsigned = [
                IrKind::U8,
                IrKind::U16,
                IrKind::U32,
                IrKind::I64,
                IrKind::I128,
            ];
            let mut k = 0;
            while k < 4 && (8u32 << k) < unit_bits {
                k += 1;
            }
            if (8u32 << k) != unit_bits {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a bit-field storage unit of no integer width",
                ))
                .into());
            }
            field.unit = IrType::scalar(if field.is_signed {
                signed[k as usize]
            } else {
                unsigned[k as usize]
            });
        }
        let kind = field.unit.kind();
        field.unit_unsigned = kind == IrKind::U8
            || kind == IrKind::U16
            || kind == IrKind::U32
            || ((kind == IrKind::I64 || kind == IrKind::I128) && !field.is_signed);
        Ok(field)
    }

    pub fn load_unit(
        &self,
        field: &BitField<'u>,
        ty: IrType,
        unit: &Place,
    ) -> Result<RValue, EmissionFailure> {
        let storage = Self::untyped_unit(unit);
        if field.split == 0 {
            return self.load(ty, &storage);
        }
        let mut offsets = [0; 4];
        let mut widths = [0; 4];
        let count = SplitPieces(field.split, &mut offsets, &mut widths);
        let mut assembled = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        for i in 0..count as usize {
            let mut piece_place = storage;
            if offsets[i] != 0 {
                let offset = crate::compat::cpp_try!(
                    self.integer(IrType::scalar(IrKind::I64), offsets[i] as u64)
                );
                piece_place.storage = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    IPK_NONE.0,
                    storage.storage,
                    &offset,
                ))
                .value;
            }
            let piece_type = PieceType(widths[i]);
            let mut piece = crate::compat::cpp_try!(self.load(piece_type, &piece_place));
            if piece_type.kind() != ty.kind() {
                piece = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, ty, &piece));
            }
            if offsets[i] != 0 {
                let shift =
                    crate::compat::cpp_try!(self.integer(ty, 8u32.wrapping_mul(offsets[i]) as u64));
                piece = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, ty, &piece, &shift, 0));
            }
            assembled = if i == 0 {
                piece
            } else {
                crate::compat::cpp_try!(self.binary(BinaryOp::Or, ty, &assembled, &piece, 0))
            };
        }
        Ok(assembled)
    }

    pub fn store_unit(
        &self,
        field: &BitField<'u>,
        ty: IrType,
        value: &RValue,
        unit: &Place,
    ) -> Result<(), EmissionFailure> {
        let storage = Self::untyped_unit(unit);
        if field.split == 0 {
            return self.store(ty, value, &storage);
        }
        let mut offsets = [0; 4];
        let mut widths = [0; 4];
        let count = SplitPieces(field.split, &mut offsets, &mut widths);
        for i in 0..count as usize {
            let mut piece = *value;
            if offsets[i] != 0 {
                let shift =
                    crate::compat::cpp_try!(self.integer(ty, 8u32.wrapping_mul(offsets[i]) as u64));
                piece = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, ty, value, &shift, 0));
            }
            let piece_type = PieceType(widths[i]);
            if piece_type.kind() != ty.kind() {
                piece =
                    crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, piece_type, &piece));
            }
            let mut piece_place = storage;
            if offsets[i] != 0 {
                let offset = crate::compat::cpp_try!(
                    self.integer(IrType::scalar(IrKind::I64), offsets[i] as u64)
                );
                piece_place.storage = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    IPK_NONE.0,
                    storage.storage,
                    &offset,
                ))
                .value;
            }
            crate::compat::cpp_try!(self.store(piece_type, &piece, &piece_place));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn read_bit_field(
        &self,
        field: &BitField<'u>,
        unit: &Place,
        typed: bool,
    ) -> Result<RValue, EmissionFailure> {
        let mut value = crate::compat::cpp_try!(self.load_unit(field, field.unit, unit));
        if field.shift != 0 {
            let shift = crate::compat::cpp_try!(self.integer(field.unit, field.shift as u64));
            value = crate::compat::cpp_try!(self.binary(
                if field.unit_unsigned {
                    BinaryOp::UShr
                } else {
                    BinaryOp::Shr
                },
                field.unit,
                &value,
                &shift,
                0,
            ));
        }
        let mask = crate::compat::cpp_try!(
            self.integer_bits(field.unit, &FieldMask(field.unit, field.width, 0, false))
        );
        value = crate::compat::cpp_try!(self.binary(BinaryOp::And, field.unit, &value, &mask, 0));
        if field.is_signed {
            value = crate::compat::cpp_try!(self.sign_extend(field, &value));
        }
        self.declared_width(field, &value, typed)
    }

    pub fn untyped_unit(unit: &Place) -> Place {
        let mut storage = *unit;
        storage.untyped = true;
        storage
    }

    pub fn declared_width(
        &self,
        field: &BitField<'u>,
        value: &RValue,
        typed: bool,
    ) -> Result<RValue, EmissionFailure> {
        let declared = integer_bits(field.declared.kind());
        let bits = integer_bits(value.r#type.kind());
        if bits == declared {
            return if !typed || value.r#type == field.declared {
                Ok(*value)
            } else {
                self.copy(field.declared, value)
            };
        }
        if bits > declared {
            return self.convert_op(ConvertOp::Trunc, field.declared, value);
        }
        self.convert_op(
            if field.is_signed {
                ConvertOp::SExt
            } else {
                ConvertOp::ZExt
            },
            field.declared,
            value,
        )
    }

    pub fn sign_extend(
        &self,
        field: &BitField<'u>,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let bits = integer_bits(field.unit.kind());
        let shift = crate::compat::cpp_try!(
            self.integer(field.unit, bits.wrapping_sub(field.width) as u64)
        );
        let up = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, field.unit, value, &shift, 0));
        let shift = crate::compat::cpp_try!(
            self.integer(field.unit, bits.wrapping_sub(field.width) as u64)
        );
        self.binary(BinaryOp::Shr, field.unit, &up, &shift, 0)
    }

    #[inline(never)]
    pub fn write_bit_field(
        &self,
        field: &BitField<'u>,
        unit: &Place,
        value: &RValue,
        typed: bool,
    ) -> Result<RValue, EmissionFailure> {
        let mask = crate::compat::cpp_try!(
            self.integer_bits(field.unit, &FieldMask(field.unit, field.width, 0, false))
        );
        let masked =
            crate::compat::cpp_try!(self.binary(BinaryOp::And, field.unit, value, &mask, 0));
        let mut result = masked;
        if field.is_signed {
            result = crate::compat::cpp_try!(self.sign_extend(field, &masked));
        }
        result = crate::compat::cpp_try!(self.declared_width(field, &result, typed));
        crate::compat::cpp_try!(self.merge_bit_field(field, field.unit, unit, &masked));
        Ok(result)
    }

    pub fn field_operation_type(&self, field: &BitField<'u>) -> &'u Type {
        let ty = field
            .variable
            .must()
            .base
            .r#type
            .get()
            .must()
            .unqualified_type();
        if ty.kind != SK::Fundamental || ty.fundamental == FundamentalType::Bool {
            return ty;
        }
        let declared = integer_bits(field.declared.kind());
        let width = if field.width < declared {
            field.width
        } else {
            declared
        };
        if width < 32 || (width == 32 && field.is_signed) {
            return self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::Int)
                .must();
        }
        if width == 32 {
            self.lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::UnsignedInt)
                .must()
        } else {
            ty
        }
    }

    pub fn merge_bit_field(
        &self,
        field: &BitField<'u>,
        ty: IrType,
        unit: &Place,
        masked: &RValue,
    ) -> Result<(), EmissionFailure> {
        let mut positioned = *masked;
        if field.shift != 0 {
            let shift = crate::compat::cpp_try!(self.integer(ty, field.shift as u64));
            positioned = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, ty, masked, &shift, 0));
        }
        let old = crate::compat::cpp_try!(self.load_unit(field, ty, unit));
        let mask = crate::compat::cpp_try!(
            self.integer_bits(ty, &FieldMask(ty, field.width, field.shift, true))
        );
        let cleared = crate::compat::cpp_try!(self.binary(BinaryOp::And, ty, &old, &mask, 0));
        let value =
            crate::compat::cpp_try!(self.binary(BinaryOp::Or, ty, &cleared, &positioned, 0));
        self.store_unit(field, ty, &value, unit)
    }

    #[inline(never)]
    pub fn to_unit(
        &self,
        field: &BitField<'u>,
        value: &RValue,
        from: &'u Type,
    ) -> Result<RValue, EmissionFailure> {
        if value.r#type == field.unit {
            return Ok(*value);
        }
        let mut bits = 0;
        let to_bits = integer_bits(field.unit.kind());
        if self.is_integer_literal(value, &mut bits) && integer_bits(value.r#type.kind()) <= 64 {
            let to_signed = !field.unit_unsigned;
            let mut folded = if to_bits >= 64 {
                bits
            } else {
                bits & ((1u64 << to_bits) - 1)
            };
            if to_signed && to_bits < 64 && (folded >> (to_bits - 1) & 1) != 0 {
                folded |= !((1u64 << to_bits) - 1);
            }
            if to_bits == 128 {
                let mut wide = integer_literal(folded as i64);
                if !to_signed {
                    wide.high = 0;
                }
                return Ok(crate::compat::cpp_try!(
                    self.integer_bits(field.unit, &wide)
                ));
            }
            return Ok(crate::compat::cpp_try!(self.integer(field.unit, folded)));
        }
        self.convert_integer(
            value,
            Some(from),
            field.unit,
            ConversionContext::Assignment,
            field.unit.kind() == IrKind::I32
                || field.unit.kind() == IrKind::I64
                || field.unit.kind() == IrKind::I8
                || field.unit.kind() == IrKind::I16,
            true,
        )
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn copy_members(
        &self,
        ty: &'u Type,
        source: Value,
        destination: Value,
    ) -> Result<bool, EmissionFailure> {
        if !self.lowering_.optimizing()
            || crate::compat::cpp_try!(self.lowering_.size_of(ty, 0)) > kMovedFields as u64 * 8
        {
            return Ok(false);
        }
        let mut fields = Vec::new();
        if !crate::compat::cpp_try!(self.lowering_.moved_fields(ty, 0, &mut fields))
            || fields.is_empty()
        {
            return Ok(false);
        }
        let mut end = 0;
        for field in &fields {
            if field.offset != end {
                return Ok(false);
            }
            end = field.offset.wrapping_add(field.bytes);
        }
        if end != crate::compat::cpp_try!(self.lowering_.size_of(ty, 0)) {
            return Ok(false);
        }
        let mut from: Place = crate::compat::zeroed::zeroed();
        from.storage = source;
        let mut to: Place = crate::compat::zeroed::zeroed();
        to.storage = destination;
        let base_from = crate::compat::cpp_try!(self.address_of(&from));
        let base_to = crate::compat::cpp_try!(self.address_of(&to));
        let mut values = Vec::new();
        for field in &fields {
            from.storage = if field.offset != 0 {
                crate::compat::cpp_try!(self.field_address(base_from, field.offset))
            } else {
                base_from
            };
            let value = crate::compat::cpp_try!(self.load(field.r#type, &from));
            crate::compat::cpp_try!(vector::push(&mut values, value));
        }
        for (k, field) in fields.iter().enumerate() {
            to.storage = if field.offset != 0 {
                crate::compat::cpp_try!(self.field_address(base_to, field.offset))
            } else {
                base_to
            };
            crate::compat::cpp_try!(self.store(field.r#type, &values[k], &to));
        }
        Ok(true)
    }

    #[inline(never)]
    pub fn copy_object(
        &self,
        ty: Option<&'u Type>,
        source: Value,
        destination: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let ty = ty.must();
        if crate::compat::cpp_try!(self.copy_volatile_array(ty, source, destination, location)) {
            return Ok(());
        }
        let empty = if self.overlapping_empty_.get() && ty.kind != SK::Array {
            ClassOfRef(ty)
        } else {
            None
        };
        if empty.is_some_and(|cls| cls.empty.get()) {
            return Ok(());
        }
        let whole = source.kind == ValueKind::Temp
            && self.builder_.temp_type(source.index as usize).kind() == IrKind::Obj;
        if !whole && crate::compat::cpp_try!(self.copy_members(ty, source, destination)) {
            return Ok(());
        }
        let mut size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
        let cls = if ty.kind == SK::Array {
            None
        } else {
            ClassOfRef(ty)
        };
        if let Some(cls) = cls
            && cls.nvsize.get() != 0
            && !whole
        {
            size = size.min(cls.nvsize.get());
        }
        if size != 0 {
            let alignment = self.lowering_.alignment_of(ty, location)?;
            self.copy_bytes(source, destination, size, alignment)?;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn copy_bytes(
        &self,
        source: Value,
        destination: Value,
        size: u64,
        alignment: u64,
    ) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(Opcode::CopyObject, IrType::scalar(IrKind::Void));
        inst.ops[0] = source;
        inst.ops[1] = destination;
        inst.immediate = size as i64;
        let mut log2 = 0;
        while (1u64 << log2) < alignment {
            log2 += 1;
        }
        inst.sub = log2 as u8;
        self.emit(&inst)?;
        Ok(())
    }

    #[inline(never)]
    pub fn lower_aggregate_helper(
        &self,
        entity: &'u ClassEntity,
        count: u32,
    ) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let stored = crate::compat::cpp_try!(self.new_slot(self.lowering_.this_name(), pointer));
        self.this_slot_.set(stored);
        let mut index = 0u32;
        {
            let incoming = RValue {
                value: Value::temp(self.builder_.parameter(index)),
                r#type: pointer,
            };
            index = index.wrapping_add(1);
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = Value::slot(self.this_slot_.get());
            crate::compat::cpp_try!(self.store(pointer, &incoming, &place));
        }
        let mut slots = Vec::new();
        let mut next_member = entity.members.get();
        while let Some(member) = next_member
            && slots.len() < count as usize
        {
            let variable = member.variable.get().must();
            let Some(ident) = variable.name.borrow() else {
                next_member = member.next.get();
                continue;
            };
            let ty = variable.r#type.get().must();
            let slot_type = if ty.is_reference() || ty.kind == SK::Array {
                pointer
            } else {
                crate::compat::cpp_try!(self.lowering_.storage_type(ty))
            };
            let name = crate::compat::cpp_try!(self.lowering_.intern_bytes(ident.spelling_bytes()));
            let slot = crate::compat::cpp_try!(self.new_slot(name, slot_type));
            crate::compat::cpp_try!(vector::push(&mut slots, slot));
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = Value::slot(slot);
            let incoming = RValue {
                value: Value::temp(self.builder_.parameter(index)),
                r#type: slot_type,
            };
            index = index.wrapping_add(1);
            crate::compat::cpp_try!(self.store(slot_type, &incoming, &place));
            next_member = member.next.get();
        }
        let mut next = 0usize;
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let variable = member.variable.handle().must().cast::<VariableEntity>();
            if variable.get().base.name.is_null() {
                next_member = member.next.get();
                continue;
            }
            let ty = variable.get().base.r#type.get().must();
            let taken = next < slots.len();
            let mut place: Place = crate::compat::zeroed::zeroed();
            if taken {
                place.storage = Value::slot(slots[next]);
                next += 1;
            }
            let offset = crate::compat::cpp_try!(self.lowering_.member_offset(variable.get(), 0));
            if ty.kind != SK::Array {
                let storage = if ty.is_reference() {
                    pointer
                } else {
                    crate::compat::cpp_try!(self.lowering_.storage_type(ty))
                };
                let value = if taken {
                    crate::compat::cpp_try!(self.load(storage, &place))
                } else {
                    crate::compat::cpp_try!(self.zero_value(ty))
                };
                let mut target: Place = crate::compat::zeroed::zeroed();
                let base = crate::compat::cpp_try!(self.this_pointer(0));
                target.storage = crate::compat::cpp_try!(self.field_address(base, offset));
                if Self::through_union(variable, Some(entity)) {
                    crate::compat::cpp_try!(self.mark_untyped(target.storage));
                }
                target.is_volatile = !ty.is_reference() && ty.cv & kVolatile != 0;
                crate::compat::cpp_try!(self.store(storage, &value, &target));
                next_member = member.next.get();
                continue;
            }
            let base = crate::compat::cpp_try!(self.this_pointer(0));
            let target = crate::compat::cpp_try!(self.field_address(base, offset));
            if Self::through_union(variable, Some(entity)) {
                crate::compat::cpp_try!(self.mark_untyped(target));
            }
            let source = crate::compat::cpp_try!(self.load(pointer, &place)).value;
            crate::compat::cpp_try!(self.copy_object(Some(ty), source, target, 0));
            next_member = member.next.get();
        }
        crate::compat::cpp_try!(self.finish_body());
        if !self.lowering_.streaming() {
            self.builder_.finish();
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn mentions(
        &self,
        root: Option<Node<'u, Expr>>,
        entity: *const Entity,
    ) -> Result<bool, EmissionFailure> {
        let base = self.throw_scan_.len();
        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(root)));
        let mut found = false;
        while !found && self.throw_scan_.len() > base {
            let ThrowScanItem::Expr(Some(e)) = self.throw_scan_.pop().must() else {
                continue;
            };
            let e = WithoutParentheses(e);
            match e.kind {
                ExprKind::Id => {
                    found = e
                        .get()
                        .facts
                        .get()
                        .is_some_and(|facts| facts.entity.ptr().cast_const() == entity);
                }
                ExprKind::Binary | ExprKind::Assign => {
                    let binary = e.cast::<BinaryExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(binary.right.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(binary.left.get()))
                    );
                }
                ExprKind::Conditional => {
                    let choice = e.cast::<ConditionalExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice.else_expr.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice.then_expr.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(choice.condition.get()))
                    );
                }
                ExprKind::Unary | ExprKind::Postfix => {
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<UnaryExpr>().get().operand.get(),
                    )));
                }
                ExprKind::Call => {
                    let call = e.cast::<CallExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(call.callee.node()))
                    );
                    for &arg in call.arguments.as_nodes() {
                        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(arg)));
                    }
                }
                ExprKind::FunctionalCast => {
                    let cast = e.cast::<FunctionalCastExpr>().get();
                    for &arg in cast.arguments.as_nodes() {
                        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(arg)));
                    }
                    crate::compat::cpp_try!(
                        self.throw_scan_
                            .push(ThrowScanItem::Expr(cast.braced.get().map(Node::upcast)))
                    );
                }
                ExprKind::Subscript => {
                    let sub = e.cast::<SubscriptExpr>().get();
                    crate::compat::cpp_try!(
                        self.throw_scan_.push(ThrowScanItem::Expr(sub.index.get()))
                    );
                    crate::compat::cpp_try!(
                        self.throw_scan_.push(ThrowScanItem::Expr(sub.base.get()))
                    );
                }
                ExprKind::Member => {
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<MemberExpr>().get().base.node(),
                    )));
                }
                ExprKind::Cast => {
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(
                        e.cast::<CastExpr>().get().operand.get(),
                    )));
                }
                ExprKind::BracedInit => {
                    let list = e.cast::<BracedInitList>().get();
                    for &elem in list.elements.as_nodes() {
                        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(elem)));
                    }
                }
                ExprKind::New => {
                    let allocation = e.cast::<NewExpr>().get();
                    for &place in allocation.placement.as_nodes() {
                        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(place)));
                    }
                    if let Some(init) = allocation.initializer.get() {
                        let init = init.get();
                        if init.kind == InitializerKind::Parenthesized {
                            for &arg in init.arguments.as_nodes() {
                                crate::compat::cpp_try!(
                                    self.throw_scan_.push(ThrowScanItem::Expr(arg))
                                );
                            }
                        } else {
                            crate::compat::cpp_try!(
                                self.throw_scan_
                                    .push(ThrowScanItem::Expr(init.expression.get()))
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        self.throw_scan_.truncate(base);
        Ok(found)
    }

    pub fn skip_item(
        &self,
        ty: &'u Type,
        list: Option<Node<'u, BracedInitList>>,
        next: &mut u32,
    ) -> Result<(), EmissionFailure> {
        let Some(list) = list else {
            return Ok(());
        };
        let list_ref = list.get();
        if *next >= list_ref.elements.len() {
            return Ok(());
        }
        let element = list_ref.elements.get(*next).must().get().must();
        if !IsSubaggregate(ty)
            || element.kind == ExprKind::BracedInit
            || InitializesSubaggregate(ty, element)
        {
            *next = next.wrapping_add(1);
            return Ok(());
        }
        if ty.kind == SK::Array {
            let elem_ty = ty.element_type().must();
            for _ in 0..ty.bound {
                if *next >= list_ref.elements.len() {
                    break;
                }
                let before = *next;
                crate::compat::cpp_try!(self.skip_item(elem_ty, Some(list), next));
                if *next == before {
                    break;
                }
            }
            return Ok(());
        }
        let mut next_member = ClassOfRef(ty).must().members.get();
        while let Some(member) = next_member {
            let variable = member.variable.get().must();
            if !variable.name.is_null() || !member.bit_field.get() {
                crate::compat::cpp_try!(self.skip_item(
                    variable.r#type.get().must(),
                    Some(list),
                    next,
                ));
            }
            next_member = member.next.get();
        }
        Ok(())
    }

    pub fn helper_members(
        &self,
        entity: &'u ClassEntity,
        list: Option<Node<'u, BracedInitList>>,
        next: &mut u32,
        full: Option<&mut bool>,
    ) -> Result<bool, EmissionFailure> {
        if entity.key.get() == TokenKind::KW_UNION
            || list.is_some_and(|l| !l.member_ordinals.is_empty())
        {
            return Ok(false);
        }
        let empty = list.is_some_and(|list| list.get().elements.is_empty());
        let mut eligible = true;
        let mut given = true;
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let variable = member.variable.handle().must();
            if variable.get().name.is_null() && member.bit_field.get() {
                next_member = member.next.get();
                continue;
            }
            if variable.get().name.is_null() {
                eligible = false;
                crate::compat::cpp_try!(self.skip_item(
                    variable.get().r#type.get().must(),
                    list,
                    next,
                ));
                next_member = member.next.get();
                continue;
            }
            let ty = variable.get().r#type.get().must();
            let present = list.is_some_and(|list| *next < list.get().elements.len());
            if !present
                && let Some(variable) = variable.downcast::<VariableEntity>()
                && !variable.get().member_initializer.is_null()
            {
                eligible = false;
            }
            if member.bit_field.get() {
                eligible = false;
            } else if ty.is_reference() || (ty.kind != SK::Array && ClassOfRef(ty).is_none()) {
                eligible = eligible && (present || (empty && !ty.is_reference()));
                given = given && present;
            } else if !IsSubaggregate(ty) {
                eligible = false;
            } else if present {
                let elem = list.must().get().elements.get(*next).must().get().must();
                if elem.kind != ExprKind::BracedInit && InitializesSubaggregate(ty, elem) {
                    eligible = false;
                }
            }
            crate::compat::cpp_try!(self.skip_item(ty, list, next));
            next_member = member.next.get();
        }
        if let Some(full) = full {
            *full = given;
        }
        Ok(eligible)
    }

    pub fn helper_eligible(
        &self,
        entity: &'u ClassEntity,
        element: &'u Type,
        list: Option<Node<'u, BracedInitList>>,
        bound: u64,
    ) -> Result<bool, EmissionFailure> {
        let mut next = 0;
        let mut named = false;
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let variable = member.variable.get().must();
            if !variable.name.is_null()
                && !crate::compat::cpp_try!(
                    self.lowering_
                        .runs_no_constructor(variable.r#type.get().must(), 0)
                )
            {
                return Ok(false);
            }
            let mut innermost = variable.r#type.get().must();
            while let Some(elem) = innermost.array_element() {
                innermost = elem;
            }
            if !variable.name.is_null()
                && !innermost.is_reference()
                && innermost.unqualified_type().class_entity().is_some()
            {
                return Ok(false);
            }
            named = named || !variable.name.is_null();
            next_member = member.next.get();
        }
        if !named {
            return Ok(false);
        }
        let Some(list) = list else {
            return Ok(false);
        };
        let list_ref = list.get();
        let mut any_full = false;
        for _ in 0..bound {
            if next >= list_ref.elements.len() {
                return Ok(false);
            }
            let item = list_ref.elements.get(next).must().get();
            let mut full = false;
            if let Some(inner_list) = item.and_then(Node::downcast::<BracedInitList>) {
                next = next.wrapping_add(1);
                let mut inner = 0;
                if !crate::compat::cpp_try!(self.helper_members(
                    entity,
                    Some(inner_list),
                    &mut inner,
                    Some(&mut full),
                )) {
                    return Ok(false);
                }
            } else if let Some(item) = item
                && InitializesSubaggregate(element, item)
            {
                return Ok(false);
            } else if !crate::compat::cpp_try!(self.helper_members(
                entity,
                if item.is_some() { Some(list) } else { None },
                &mut next,
                Some(&mut full),
            )) {
                return Ok(false);
            }
            any_full = any_full || full;
        }
        Ok(any_full)
    }

    #[inline(never)]
    pub fn helper_shape(
        &self,
        entity: &'u ClassEntity,
        list: Option<Node<'u, BracedInitList>>,
        count: &mut u32,
    ) -> Result<bool, EmissionFailure> {
        if entity.key.get() == TokenKind::KW_UNION
            || !entity.bases.is_null()
            || list.is_some_and(|list| {
                !list.get().result_source.is_null() || !list.member_ordinals.is_empty()
            })
        {
            return Ok(false);
        }
        let mut next = 0;
        let mut index = 0u32;
        let mut omitted = false;
        *count = 0;
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            let variable = member.variable.handle().must();
            if variable.get().name.is_null() && member.bit_field.get() {
                next_member = member.next.get();
                continue;
            }
            if variable.get().name.is_null() {
                return Ok(false);
            }
            index = index.wrapping_add(1);
            let ty = variable.get().r#type.get().must();
            if member.bit_field.get()
                || ty.kind == SK::Array
                || (!ty.is_reference() && ClassOfRef(ty).is_some())
            {
                return Ok(false);
            }
            if list.is_some_and(|list| next < list.get().elements.len()) {
                if omitted {
                    return Ok(false);
                }
                *count = index;
            } else {
                if let Some(variable) = variable.downcast::<VariableEntity>()
                    && !variable.get().member_initializer.is_null()
                {
                    return Ok(false);
                }
                omitted = true;
            }
            crate::compat::cpp_try!(self.skip_item(ty, list, &mut next));
            next_member = member.next.get();
        }
        Ok(*count != 0)
    }

    #[inline(never)]
    pub fn aggregate_helper_call(
        &self,
        entity: &'u ClassEntity,
        count: u32,
        object: Value,
        (list, next): (Option<Node<'u, BracedInitList>>, &mut u32),
        location: u32,
        cv: u32,
    ) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        let mut taken = 0u32;
        let mut next_member = entity.members.get();
        while let Some(member) = next_member
            && taken < count
        {
            let variable = member.variable.get().must();
            if variable.name.is_null() {
                next_member = member.next.get();
                continue;
            }
            taken = taken.wrapping_add(1);
            let ty = variable.r#type.get().must();
            if ty.kind == SK::Array {
                let mut temporary: Place = crate::compat::zeroed::zeroed();
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                temporary.storage = Value::slot(crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::Argarr, storage)
                ));
                let address = crate::compat::cpp_try!(self.address_of(&temporary));
                crate::compat::cpp_try!(self.structured_item(
                    ty,
                    address,
                    (list, next),
                    location,
                    false,
                    false
                ));
                crate::compat::cpp_try!(self.arguments_.push(address));
                next_member = member.next.get();
                continue;
            }
            let mut element = if let Some(list) = list
                && *next < list.get().elements.len()
            {
                let e = list.get().elements.get(*next).must().get();
                *next = next.wrapping_add(1);
                e
            } else {
                None
            };
            let lanes = VectorLanes(ty, element);
            if let Some(elem) = element {
                if ty.is_reference() {
                    element = Some(Self::reference_initializer(elem));
                } else if let Some(inner) = elem.downcast::<BracedInitList>() {
                    let inner = inner.get();
                    element = if inner.elements.is_empty() {
                        None
                    } else {
                        inner.elements.get(0).must().get()
                    };
                }
            }
            if ty.is_reference() {
                let elem = element.must();
                let bound = if let Some(owner) = self.aggregate_extension_.get() {
                    crate::compat::cpp_try!(self.bind_extended(elem, ty, Some(owner)))
                } else {
                    crate::compat::cpp_try!(self.bind_reference(
                        elem,
                        ty,
                        ConversionContext::Initialization,
                        false,
                    ))
                };
                crate::compat::cpp_try!(self.arguments_.push(bound));
            } else if let Some(lanes) = lanes {
                let value = crate::compat::cpp_try!(self.vector_list(ty, lanes));
                crate::compat::cpp_try!(self.arguments_.push(value.value));
            } else {
                let value = if let Some(elem) = element {
                    let operand =
                        crate::compat::cpp_try!(self.operand(elem, ConversionContext::Argument));
                    crate::compat::cpp_try!(self.fit(&operand, ty))
                } else {
                    crate::compat::cpp_try!(self.zero_value(ty))
                };
                crate::compat::cpp_try!(self.arguments_.push(value.value));
            }
            next_member = member.next.get();
        }
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.aggregate_helper(entity, taken, cv)
        ));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.lowering_.counters_.instructions.get();
            counter.pre_increment();
            self.lowering_.counters_.instructions.set(counter);
        }
        if self.terminated_.get() {
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(block));
        }
        crate::compat::cpp_try!(self.arguments_.with_range(base.., |args| {
            self.builder_
                .call(IrType::scalar(IrKind::Void), callee, args, kNoId, 0, 0)
        }));
        self.arguments_.truncate(base);
        Ok(())
    }
}

pub(super) struct AsmCaptureDesignator<'op, 'p, 'a, 'u> {
    lowering: FunctionLowering<'p, 'a, 'u>,
    target: Node<'u, Expr>,
    update: &'op mut BitFieldUpdate<'u>,
    capture: &'op mut AsmOutputCapture<'u>,
}

pub(super) struct AsmPendingDesignator<'op, 'p, 'a, 'u> {
    lowering: FunctionLowering<'p, 'a, 'u>,
    operand: Node<'u, Expr>,
    update: &'op mut BitFieldUpdate<'u>,
    capture: &'op mut AsmOutputCapture<'u>,
}

impl<'op, 'p, 'a, 'u> AsmCaptureDesignator<'op, 'p, 'a, 'u> {
    pub(super) fn is_assignment(&self) -> bool {
        self.target.kind == ExprKind::Assign
    }

    pub(super) fn push_assignment(
        self,
    ) -> Result<AsmPendingDesignator<'op, 'p, 'a, 'u>, EmissionFailure> {
        let assignment = self.target.downcast::<BinaryExpr>().must();
        let mut inner = self.lowering.assignment_update(assignment);
        let operand = assignment.get().left.get().must();
        inner.r#type = operand.get().facts.get().must().r#type.get();
        self.lowering.update_operand(&mut inner, None)?;
        self.push(operand, inner)
    }

    pub(super) fn push_prefix(
        self,
    ) -> Result<AsmPendingDesignator<'op, 'p, 'a, 'u>, EmissionFailure> {
        let step = self.target.downcast::<UnaryExpr>().must();
        let inner = BitFieldUpdate {
            kind: BitFieldUpdateKind::Increment,
            op: 0,
            decrement: step.op == TokenKind::OP_DEC,
            prefix: true,
            source: None,
            r#type: None,
            operation: None,
            evaluated: false,
            right: crate::compat::zeroed::zeroed(),
            location: self.target.location,
        };
        self.push(step.get().operand.get().must(), inner)
    }

    fn push(
        self,
        operand: Node<'u, Expr>,
        inner: BitFieldUpdate<'u>,
    ) -> Result<AsmPendingDesignator<'op, 'p, 'a, 'u>, EmissionFailure> {
        vector::push(&mut self.capture.pending, inner)?;
        Ok(AsmPendingDesignator {
            lowering: self.lowering,
            operand,
            update: self.update,
            capture: self.capture,
        })
    }
}

impl<'op, 'p, 'a, 'u> AsmPendingDesignator<'op, 'p, 'a, 'u> {
    pub(super) fn lower(self) -> Result<RValue, EmissionFailure> {
        let value =
            self.lowering
                .update_bit_field(self.operand, self.update, Some(self.capture))?;
        self.capture.pending.pop();
        Ok(value)
    }
}

pub(super) struct AsmCaseCapture<'op, 'p, 'a, 'u> {
    lowering: FunctionLowering<'p, 'a, 'u>,
    capture: &'op mut AsmOutputCapture<'u>,
    field: Option<&'op BitField<'u>>,
    place: &'op Place,
    ty: &'u Type,
}

pub(super) struct PreparedAsmCase<'u>(AsmOutputCase<'u>);

impl PreparedAsmCase<'_> {
    pub(super) fn without_known_address(&mut self) {
        self.0.place.has_known = false;
    }

    pub(super) fn storage(&self) -> (Place, IrType) {
        (self.0.place, self.0.r#type)
    }
}

impl<'op, 'p, 'a, 'u> AsmCaseCapture<'op, 'p, 'a, 'u> {
    pub(super) fn lowering(&self) -> FunctionLowering<'p, 'a, 'u> {
        self.lowering
    }

    pub(super) fn place(&self) -> &Place {
        self.place
    }

    pub(super) fn capture(&self) -> &AsmOutputCapture<'u> {
        self.capture
    }

    pub(super) fn replay_pending(&mut self, i: usize) -> Result<(), EmissionFailure> {
        let pending = &mut self.capture.pending[i];
        debug_assert!(pending.kind != BitFieldUpdateKind::Capture);
        if let Some(field) = self.field {
            self.lowering
                .apply_bit_field_update(field, self.place, pending, None)?;
        } else {
            self.lowering
                .apply_object_update_at(self.ty, self.place, pending, None)?;
        }
        Ok(())
    }

    pub(super) fn prepare_case(&self) -> Result<PreparedAsmCase<'u>, SymbolFailure> {
        Ok(PreparedAsmCase(AsmOutputCase {
            field: self.field.copied(),
            place: *self.place,
            r#type: self
                .lowering
                .lowering_
                .storage_type(self.ty.unqualified_type())?,
        }))
    }

    pub(super) fn publish_case(&mut self, target: PreparedAsmCase<'u>) -> Result<(), BadAlloc> {
        vector::push(&mut self.capture.cases, target.0)
    }

    pub(super) fn read_case(&self, ty: IrType, target: &Place) -> Result<RValue, EmissionFailure> {
        if let Some(field) = self.field {
            self.lowering.read_bit_field(field, target, true)
        } else {
            self.lowering.load(ty, target)
        }
    }
}

pub(super) struct ArrayTailInput<'p, 'a, 'u> {
    lower: FunctionLowering<'p, 'a, 'u>,
    array: &'u Type,
    base: Value,
    first: u64,
    count: Option<u64>,
    location: u32,
}

pub(super) struct ArrayTailWork<'p, 'a, 'u> {
    lower: FunctionLowering<'p, 'a, 'u>,
    source_element: &'u Type,
    tail: &'u Type,
    address: Value,
    size: u64,
    count: u64,
    location: u32,
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn emit_array_omission(
        &self,
        ty: &'u Type,
        base: Value,
        first: u64,
        count: Option<u64>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        ArrayTailInput {
            lower: *self,
            array: ty,
            base,
            first,
            count,
            location,
        }
        .emit_range()
    }
}

impl<'p, 'a, 'u> ArrayTailInput<'p, 'a, 'u> {
    pub(super) fn prepare(self) -> Result<ArrayTailWork<'p, 'a, 'u>, EmissionFailure> {
        let count = self
            .count
            .unwrap_or_else(|| self.array.bound.wrapping_sub(self.first));
        let source_element = self.array.array_element().must();
        let size = cpp_try!(self.lower.lowering_.size_of(source_element, self.location));
        let address = cpp_try!(self.lower.structured_element(
            self.base,
            source_element,
            self.first,
            self.location,
            false,
        ));
        let tail = cpp_try!(self.lower.lowering_.unit_graph().types.array(
            source_element,
            count,
            None
        ));
        Ok(ArrayTailWork {
            lower: self.lower,
            source_element,
            tail,
            address,
            size,
            count,
            location: self.location,
        })
    }
}

#[path = "aggregate_lowering/bit_fields.rs"]
mod bit_fields;
#[path = "aggregate_lowering/initializers.rs"]
mod initializers;
