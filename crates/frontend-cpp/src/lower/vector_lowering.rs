#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/vector_lowering.cpp.
use super::conversions_h::IsFloating;
use super::fundamental_type_h::FundamentalType;
use super::ir_symbol_model_h::*;
use super::program_lowering_h::UnitLowering;
use super::semantic_types_h::Type;
use super::symbol_lowering_cpp::SymbolFailure;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::node::{Must as _, Node};

fn BoolLanes(vector: &Type) -> bool {
    vector
        .unqualified_type()
        .element_type()
        .must()
        .unqualified_type()
        .fundamental
        == FundamentalType::Bool
}
/// Source-selected vector, with its owning emitter and published type
/// retained together. Only vector and lane layout/emission demands are lent.
#[derive(Clone, Copy)]
pub(super) struct VectorLayout<'p, 'a, 'u> {
    lower: FunctionLowering<'p, 'a, 'u>,
    vector: &'u Type,
}

pub(super) struct ScalarLane<'p, 'a, 'u> {
    lower: FunctionLowering<'p, 'a, 'u>,
    lane: &'u Type,
}

/// A destination initialized by the original zeroed vector demand. The
/// address and slot remain distinct, as in the source's later load sites.
pub(super) struct VectorLanes<'p, 'a, 'u> {
    layout: VectorLayout<'p, 'a, 'u>,
    address: Value,
    slot: u32,
}

impl<'p, 'a, 'u> VectorLayout<'p, 'a, 'u> {
    pub(super) fn new(lower: FunctionLowering<'p, 'a, 'u>, vector: &'u Type) -> Self {
        Self { lower, vector }
    }

    #[inline(always)]
    pub(super) fn lowering(&self) -> FunctionLowering<'p, 'a, 'u> {
        self.lower
    }

    #[inline(always)]
    pub(super) fn bound(&self) -> u64 {
        self.vector.bound
    }

    #[inline(always)]
    pub(super) fn unqualified_bound(&self) -> u64 {
        self.vector.unqualified_type().bound
    }

    pub(super) fn lane(&self) -> ScalarLane<'p, 'a, 'u> {
        ScalarLane {
            lower: self.lower,
            lane: self.vector.element_type().must(),
        }
    }

    pub(super) fn unqualified_lane(&self) -> ScalarLane<'p, 'a, 'u> {
        let lane = self.vector.unqualified_type().element_type().must();
        ScalarLane {
            lower: self.lower,
            lane,
        }
    }

    pub(super) fn registered(&self) -> Result<bool, SymbolFailure> {
        self.lower.lowering_.register_vector(self.vector)
    }

    pub(super) fn spread_registered(
        &self,
        value: &RValue,
    ) -> Result<Option<RValue>, EmissionFailure> {
        let mut form = VectorOp::Pzero;
        if !self.lower.vector_scalar_form(self.vector, &mut form)? {
            return Ok(None);
        }
        self.lower.spread_vector(self.vector, form, value).map(Some)
    }

    pub(super) fn zeroed(&self) -> Result<VectorLanes<'p, 'a, 'u>, EmissionFailure> {
        let mut slot = kNoId;
        let address = self.lower.zeroed_vector(self.vector, &mut slot)?;
        Ok(VectorLanes {
            layout: *self,
            address,
            slot,
        })
    }

    pub(super) fn read_lane(&self, address: Value, lane: u64) -> Result<RValue, EmissionFailure> {
        self.lower.vector_lane(address, self.vector, lane)
    }
}

impl ScalarLane<'_, '_, '_> {
    pub(super) fn storage(&self) -> Result<IrType, SymbolFailure> {
        self.lower.lowering_.storage_type(self.lane)
    }

    pub(super) fn bytes(&self) -> Result<u64, super::program_lowering_cpp::BaseRouteFailure> {
        self.lower.lowering_.size_of(self.lane, 0)
    }

    pub(super) fn fit(&self, value: &RValue) -> Result<RValue, EmissionFailure> {
        self.lower.fit(value, self.lane)
    }
}

impl VectorLanes<'_, '_, '_> {
    pub(super) fn write(&self, lane: u64, value: &RValue) -> Result<(), EmissionFailure> {
        self.layout
            .lower
            .set_vector_lane(self.address, self.layout.vector, lane, value)
    }

    pub(super) fn finish(&self) -> Result<RValue, EmissionFailure> {
        self.layout
            .lower
            .finish_lanes(self.layout.vector, self.slot)
    }

    pub(super) fn read_address(&self) -> Result<RValue, EmissionFailure> {
        self.read(self.address)
    }

    pub(super) fn read_slot(&self) -> Result<RValue, EmissionFailure> {
        self.read(Value::slot(self.slot))
    }

    fn read(&self, storage: Value) -> Result<RValue, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = storage;
        let ty = self
            .layout
            .lower
            .lowering_
            .storage_type(self.layout.vector)?;
        self.layout.lower.load(ty, &place)
    }
}

pub(super) struct VectorCastInput<'p, 'a, 'u> {
    layout: VectorLayout<'p, 'a, 'u>,
    original: &'u Type,
}

impl<'p, 'a, 'u> VectorCastInput<'p, 'a, 'u> {
    pub(super) fn new(
        lower: &FunctionLowering<'p, 'a, 'u>,
        vector: &'u Type,
        original: &'u Type,
    ) -> Self {
        Self {
            layout: VectorLayout::new(*lower, vector),
            original,
        }
    }

    pub(super) fn layout(&self) -> VectorLayout<'p, 'a, 'u> {
        self.layout
    }

    pub(super) fn convert(
        &self,
        value: &RValue,
    ) -> Result<(RValue, ScalarLane<'p, 'a, 'u>), EmissionFailure> {
        let lane = self.layout.lane();
        let converted = self.layout.lower.convert(
            value,
            self.original,
            lane.lane,
            ConversionContext::Cast,
            false,
        )?;
        Ok((converted, lane))
    }
}

pub(super) struct VectorListInput<'p, 'a, 'u> {
    layout: VectorLayout<'p, 'a, 'u>,
    list: Node<'u, BracedInitList>,
}

impl<'p, 'a, 'u> VectorListInput<'p, 'a, 'u> {
    fn new(
        lower: &FunctionLowering<'p, 'a, 'u>,
        vector: &'u Type,
        list: Node<'u, BracedInitList>,
    ) -> Self {
        Self {
            layout: VectorLayout::new(*lower, vector),
            list,
        }
    }

    pub(super) fn layout(&self) -> VectorLayout<'p, 'a, 'u> {
        self.layout
    }

    pub(super) fn element_count(&self) -> u32 {
        self.list.elements.len()
    }

    pub(super) fn operand(&self, index: u32) -> Result<RValue, EmissionFailure> {
        let item = self.list.get().elements.as_nodes()[index as usize].must();
        self.layout
            .lower
            .operand(item, ConversionContext::Initialization)
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn register_vector(&self, r#type: &'u Type) -> Result<bool, SymbolFailure> {
        let vector = r#type.unqualified_type();
        Ok(crate::compat::cpp_try!(self.size_of(vector, 0)) == 16
            && !BoolLanes(vector)
            && !(vector.bound == 1 && IsFloating(vector.element_type().must().unqualified_type())))
    }
    pub fn vector_classes(&self, r#type: &'u Type) -> Result<u8, SymbolFailure> {
        if !self.object_mode_.get() {
            return Ok(0);
        }
        let vector = r#type.unqualified_type();
        let lane = vector.element_type().must().unqualified_type();
        let bytes = crate::compat::cpp_try!(self.size_of(vector, 0));
        if vector.bound == 1 && IsFloating(lane) {
            return Ok(OC_STATED.0 | OC_MEMORY.0);
        }
        if bytes <= 4 {
            return Ok(if IsFloating(lane) {
                OC_STATED.0 | EB_SSE.0
            } else {
                OC_STATED.0 | EB_INTEGER.0
            });
        }
        if bytes == 8 {
            return Ok(OC_STATED.0 | EB_SSE.0);
        }
        if bytes == 16 {
            return Ok(OC_STATED.0 | EB_SSE.0 | (EB_SSEUP.0 << 2));
        }
        Ok(OC_STATED.0 | OC_MEMORY.0)
    }
}

use super::ast_expressions_h::{
    BinaryExpr, BracedInitList, BuiltinTraitExpr, Expr, ExprKind, SubscriptExpr,
};
use super::expression_facts_h::ValueCategory;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type as IrType, TypeKind as IrKind, UnaryOp,
    VectorOp,
};
use super::program_lowering_h::{LoweringError, SoftFloat, SoftFloatOf};
use super::semantic_types_h::{TypeKind as SK, kVolatile};
const kMaxUnrolledLanes: u64 = 64;
fn SignedLane(lane: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IsFloating(lane) || (IntegralKindOf(lane, &mut kind) && kind.is_signed && kind.bits > 1)
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn vector_storage(&self, value: &RValue) -> Result<Value, EmissionFailure> {
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Vector, value.r#type)
        ));
        crate::compat::cpp_try!(self.store(value.r#type, value, &storage));
        self.address_of(&storage)
    }
    #[inline(never)]
    pub fn vector_lane(
        &self,
        address: Value,
        vector: &'u Type,
        lane: u64,
    ) -> Result<RValue, EmissionFailure> {
        let i64 = IrType::scalar(IrKind::I64);
        let i8 = IrType::scalar(IrKind::I8);
        let u8 = IrType::scalar(IrKind::U8);
        let mut place: Place = crate::compat::zeroed::zeroed();
        if BoolLanes(vector) {
            let offset = crate::compat::cpp_try!(self.integer(i64, lane / 8));
            place.storage =
                crate::compat::cpp_try!(self.index(i8, IPK_FIELD.0, address, &offset)).value;
            let mut byte = crate::compat::cpp_try!(self.load(u8, &place));
            if !lane.is_multiple_of(8) {
                let amount = crate::compat::cpp_try!(self.integer(u8, lane % 8));
                byte = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, u8, &byte, &amount, 0));
            }
            let one = crate::compat::cpp_try!(self.integer(u8, 1));
            return self.binary(BinaryOp::And, u8, &byte, &one, 0);
        }
        let element = vector.unqualified_type().element_type().must();
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
        let offset = crate::compat::cpp_try!(self.integer(i64, lane.wrapping_mul(size)));
        place.storage =
            crate::compat::cpp_try!(self.index(i8, IPK_FIELD.0, address, &offset)).value;
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn set_vector_lane(
        &self,
        address: Value,
        vector: &'u Type,
        lane: u64,
        value: &RValue,
    ) -> Result<(), EmissionFailure> {
        let i64 = IrType::scalar(IrKind::I64);
        let i8 = IrType::scalar(IrKind::I8);
        let u8 = IrType::scalar(IrKind::U8);
        let mut place: Place = crate::compat::zeroed::zeroed();
        if BoolLanes(vector) {
            let offset = crate::compat::cpp_try!(self.integer(i64, lane / 8));
            place.storage =
                crate::compat::cpp_try!(self.index(i8, IPK_FIELD.0, address, &offset)).value;
            let mut bit = if value.r#type.kind() == IrKind::U8 {
                *value
            } else {
                crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, u8, value))
            };
            if !lane.is_multiple_of(8) {
                let amount = crate::compat::cpp_try!(self.integer(u8, lane % 8));
                bit = crate::compat::cpp_try!(self.binary(BinaryOp::Shl, u8, &bit, &amount, 0));
            }
            let old = crate::compat::cpp_try!(self.load(u8, &place));
            let byte = crate::compat::cpp_try!(self.binary(BinaryOp::Or, u8, &old, &bit, 0));
            return self.store(u8, &byte, &place);
        }
        let element = vector.unqualified_type().element_type().must();
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
        let offset = crate::compat::cpp_try!(self.integer(i64, lane.wrapping_mul(size)));
        place.storage =
            crate::compat::cpp_try!(self.index(i8, IPK_FIELD.0, address, &offset)).value;
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
        self.store(storage, value, &place)
    }
    #[inline(never)]
    pub fn zeroed_vector(
        &self,
        vector: &'u Type,
        slot: &mut u32,
    ) -> Result<Value, EmissionFailure> {
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        if vector.unqualified_type().bound > kMaxUnrolledLanes {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a vector operation on more than 64 lanes",
            ))
            .into());
        }
        *slot = crate::compat::cpp_try!(self.generated_slot(SlotKind::Vector, ty));
        let mut zero = make_instruction(Opcode::ZeroInit, IrType::scalar(IrKind::Void));
        zero.ops[0] = Value::slot(*slot);
        zero.immediate = if ty.is_vector() {
            16
        } else {
            ty.bytes() as i64
        };
        zero.sub = if ty.is_vector() {
            4
        } else {
            ty.align_log2() as u8
        };
        crate::compat::cpp_try!(self.emit(&zero));
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(*slot);
        self.address_of(&place)
    }
    #[inline(never)]
    pub fn vector_lane_place(
        &self,
        expr: Node<'u, SubscriptExpr>,
    ) -> Result<Place, EmissionFailure> {
        let base = WithoutParentheses(expr.get().base.get().must());
        let place = crate::compat::cpp_try!(self.glvalue(base));
        let address = crate::compat::cpp_try!(self.address_of(&place));
        let i64 = IrType::scalar(IrKind::I64);
        let target = self
            .lowering_
            .unit_graph()
            .types
            .fundamental_ref(FundamentalType::LongInt)
            .must();
        let index = expr.get().index.get().must();
        let value = crate::compat::cpp_try!(self.rvalue(index));
        let mut offset = crate::compat::cpp_try!(
            self.convert(
                &value,
                WithoutParentheses(index)
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
                target,
                ConversionContext::Additive,
                false,
            )
        );
        let expr_type = expr.get().base_.facts.get().must().r#type.get().must();
        let size = crate::compat::cpp_try!(self.lowering_.size_of(expr_type, expr.base_.location));
        let scale = crate::compat::cpp_try!(self.integer(i64, size));
        offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &offset, &scale, 0));
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            IPK_ARRAY_ELEMENT.0,
            address,
            &offset,
        ))
        .value;
        Self::qualify(&mut place, expr_type);
        Ok(place)
    }
    #[inline(never)]
    pub fn vector_lane_value(
        &self,
        expr: Node<'u, SubscriptExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let mut direct = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if crate::compat::cpp_try!(self.direct_vector_lane(expr, &mut direct)) {
            return Ok(direct);
        }
        let base = WithoutParentheses(expr.get().base.get().must());
        let base_facts = base.get().facts.get().must();
        let vector = base_facts.r#type.get().must();
        if !BoolLanes(vector) {
            let expr_type = expr.get().base_.facts.get().must().r#type.get().must();
            if base_facts.category() != ValueCategory::PRValue {
                let place = crate::compat::cpp_try!(self.vector_lane_place(expr));
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(expr_type));
                return self.load(storage, &place);
            }
            let value = crate::compat::cpp_try!(self.rvalue(base));
            let address = crate::compat::cpp_try!(self.vector_storage(&value));
            let i64 = IrType::scalar(IrKind::I64);
            let target = self
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::LongInt)
                .must();
            let index = expr.get().index.get().must();
            let value = crate::compat::cpp_try!(self.rvalue(index));
            let mut offset = crate::compat::cpp_try!(
                self.convert(
                    &value,
                    WithoutParentheses(index)
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must(),
                    target,
                    ConversionContext::Additive,
                    false,
                )
            );
            let size =
                crate::compat::cpp_try!(self.lowering_.size_of(expr_type, expr.base_.location));
            let scale = crate::compat::cpp_try!(self.integer(i64, size));
            offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &offset, &scale, 0));
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                IPK_ARRAY_ELEMENT.0,
                address,
                &offset,
            ))
            .value;
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(expr_type));
            return self.load(storage, &place);
        }
        let address = if base_facts.category() != ValueCategory::PRValue {
            let place = crate::compat::cpp_try!(self.glvalue(base));
            crate::compat::cpp_try!(self.address_of(&place))
        } else {
            let value = crate::compat::cpp_try!(self.rvalue(base));
            crate::compat::cpp_try!(self.vector_storage(&value))
        };
        let i64 = IrType::scalar(IrKind::I64);
        let u8 = IrType::scalar(IrKind::U8);
        let target = self
            .lowering_
            .unit_graph()
            .types
            .fundamental_ref(FundamentalType::LongInt)
            .must();
        let index = expr.get().index.get().must();
        let value = crate::compat::cpp_try!(self.rvalue(index));
        let position = crate::compat::cpp_try!(
            self.convert(
                &value,
                WithoutParentheses(index)
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
                target,
                ConversionContext::Additive,
                false,
            )
        );
        let mut byte: Place = crate::compat::zeroed::zeroed();
        let three = crate::compat::cpp_try!(self.integer(i64, 3));
        let offset = crate::compat::cpp_try!(self.binary(BinaryOp::Shr, i64, &position, &three, 0));
        byte.storage = crate::compat::cpp_try!(self.index(
            IrType::scalar(IrKind::I8),
            IPK_ARRAY_ELEMENT.0,
            address,
            &offset,
        ))
        .value;
        let seven = crate::compat::cpp_try!(self.integer(i64, 7));
        let masked = crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, &position, &seven, 0));
        let shift = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, u8, &masked));
        // GNU evaluates the outer mask integer before the nested byte read.
        let one = crate::compat::cpp_try!(self.integer(u8, 1));
        let byte = crate::compat::cpp_try!(self.load(u8, &byte));
        let shifted = crate::compat::cpp_try!(self.binary(BinaryOp::UShr, u8, &byte, &shift, 0));
        self.binary(BinaryOp::And, u8, &shifted, &one, 0)
    }
    #[inline(never)]
    pub fn vector_list(
        &self,
        vector: &'u Type,
        list: Node<'u, BracedInitList>,
    ) -> Result<RValue, EmissionFailure> {
        let mut direct = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if crate::compat::cpp_try!(self.direct_vector_list(vector, list, &mut direct)) {
            return Ok(direct);
        }
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        let lane = vector.unqualified_type().element_type().must();
        let elements = list.get().elements.as_nodes();
        for (i, element) in elements.iter().enumerate() {
            let value = crate::compat::cpp_try!(
                self.operand(element.must(), ConversionContext::Initialization)
            );
            let value = crate::compat::cpp_try!(self.fit(&value, lane));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i as u64, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn vector_compare(
        &self,
        expr: Node<'u, BinaryExpr>,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let op = expr.op;
        let left_expr = WithoutParentheses(expr.get().left.get().must());
        let right_expr = WithoutParentheses(expr.get().right.get().must());
        let left_vector = left_expr
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == SK::Vector;
        let right_vector = right_expr
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == SK::Vector;
        let vector = (if left_vector { left_expr } else { right_expr })
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let result = expr.get().base_.facts.get().must().r#type.get().must();
        let lane = vector
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        let is_signed = SignedLane(lane);
        let soft = SoftFloatOf(lane);
        let predicate = match op {
            TokenKind::OP_EQ => ComparePredicate::Eq,
            TokenKind::OP_NE => ComparePredicate::Ne,
            TokenKind::OP_LT => {
                if is_signed {
                    ComparePredicate::Lt
                } else {
                    ComparePredicate::Ult
                }
            }
            TokenKind::OP_LE => {
                if is_signed {
                    ComparePredicate::Le
                } else {
                    ComparePredicate::Ule
                }
            }
            TokenKind::OP_GT => {
                if is_signed {
                    ComparePredicate::Gt
                } else {
                    ComparePredicate::Ugt
                }
            }
            _ => {
                if is_signed {
                    ComparePredicate::Ge
                } else {
                    ComparePredicate::Uge
                }
            }
        };
        let mut direct = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if crate::compat::cpp_try!(self.direct_vector_compare(
            op,
            vector,
            (left, left_vector),
            (right, right_vector),
            &mut direct,
        )) {
            return Ok(direct);
        }
        let a = if left_vector {
            crate::compat::cpp_try!(self.vector_storage(left))
        } else {
            Value::none()
        };
        let b = if right_vector {
            crate::compat::cpp_try!(self.vector_storage(right))
        } else {
            Value::none()
        };
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(result, &mut slot));
        let truth_type = crate::compat::cpp_try!(
            self.lowering_
                .storage_type(result.unqualified_type().element_type().must())
        );
        let i64 = IrType::scalar(IrKind::I64);
        for i in 0..vector.unqualified_type().bound {
            let x = if left_vector {
                crate::compat::cpp_try!(self.vector_lane(a, vector, i))
            } else {
                *left
            };
            let y = if right_vector {
                crate::compat::cpp_try!(self.vector_lane(b, vector, i))
            } else {
                *right
            };
            let truth = if soft != SoftFloat::None {
                crate::compat::cpp_try!(self.soft_compare(predicate, soft, &x, &y))
            } else {
                crate::compat::cpp_try!(self.compare(predicate, x.r#type, &x, &y))
            };
            if BoolLanes(result) {
                crate::compat::cpp_try!(self.set_vector_lane(out, result, i, &truth));
            } else {
                let zero = crate::compat::cpp_try!(self.integer(i64, 0));
                let mask =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &zero, &truth, 0));
                let mask = if truth_type.kind() == IrKind::I64 {
                    mask
                } else {
                    crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, truth_type, &mask))
                };
                crate::compat::cpp_try!(self.set_vector_lane(out, result, i, &mask));
            }
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(result));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn vector_arithmetic(
        &self,
        expr: Node<'u, BinaryExpr>,
        left: &RValue,
        right: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let right_vector = WithoutParentheses(expr.get().right.get().must())
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == SK::Vector;
        let left_vector = WithoutParentheses(expr.get().left.get().must())
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == SK::Vector;
        self.vector_operation(
            expr.op,
            expr.get().base_.facts.get().must().r#type.get().must(),
            left,
            left_vector,
            right,
            right_vector,
        )
    }
    #[inline(never)]
    pub fn vector_operation(
        &self,
        op: TokenKind,
        vector: &'u Type,
        left: &RValue,
        left_vector: bool,
        right: &RValue,
        right_vector: bool,
    ) -> Result<RValue, EmissionFailure> {
        let lane = vector
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        let mut direct = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if left_vector
            && !right_vector
            && crate::compat::cpp_try!(self.direct_vector_shift(
                op,
                vector,
                left,
                right,
                &mut direct,
            ))
        {
            return Ok(direct);
        }
        if crate::compat::cpp_try!(self.direct_vector_operation(
            op,
            vector,
            (left, left_vector),
            (right, right_vector),
            &mut direct,
        )) {
            return Ok(direct);
        }
        let a = if left_vector {
            crate::compat::cpp_try!(self.vector_storage(left))
        } else {
            Value::none()
        };
        let b = if right_vector {
            crate::compat::cpp_try!(self.vector_storage(right))
        } else {
            Value::none()
        };
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..vector.unqualified_type().bound {
            let x = if left_vector {
                crate::compat::cpp_try!(self.vector_lane(a, vector, i))
            } else {
                *left
            };
            let y = if right_vector {
                crate::compat::cpp_try!(self.vector_lane(b, vector, i))
            } else {
                *right
            };
            let value = crate::compat::cpp_try!(self.arithmetic_op(op.0 as u32, lane, &x, &y));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn vector_unary(
        &self,
        op: TokenKind,
        vector: &'u Type,
        value: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let lane = vector
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        let a = crate::compat::cpp_try!(self.vector_storage(value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..vector.unqualified_type().bound {
            let x = crate::compat::cpp_try!(self.vector_lane(a, vector, i));
            let y = if op == TokenKind::OP_COMPL {
                crate::compat::cpp_try!(self.unary(UnaryOp::BitNot, &x))
            } else if x.r#type.is_object() && SoftFloatOf(lane) != SoftFloat::None {
                crate::compat::cpp_try!(self.soft_negate(SoftFloatOf(lane), &x))
            } else {
                crate::compat::cpp_try!(self.unary(UnaryOp::Neg, &x))
            };
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &y));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn convert_vector(
        &self,
        expr: Node<'u, BuiltinTraitExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let operand = expr.get().operand.get().must();
        let from = WithoutParentheses(operand)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let to = expr
            .get()
            .base_
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let value = crate::compat::cpp_try!(self.operand(operand, ConversionContext::Operand));
        let source = crate::compat::cpp_try!(self.vector_storage(&value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(to, &mut slot));
        let from_lane = from.element_type().must().unqualified_type();
        let to_lane = to.element_type().must().unqualified_type();
        for i in 0..to.bound {
            let mut value = crate::compat::cpp_try!(self.vector_lane(source, from, i));
            if BoolLanes(from) {
                let boolean = self
                    .lowering_
                    .unit_graph()
                    .types
                    .fundamental_ref(FundamentalType::Bool)
                    .must();
                let converted = crate::compat::cpp_try!(self.convert(
                    &value,
                    boolean,
                    to_lane,
                    ConversionContext::Cast,
                    false,
                ));
                crate::compat::cpp_try!(self.set_vector_lane(out, to, i, &converted));
                continue;
            }
            value = crate::compat::cpp_try!(self.convert(
                &value,
                from_lane,
                to_lane,
                ConversionContext::Cast,
                false,
            ));
            crate::compat::cpp_try!(self.set_vector_lane(out, to, i, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn bit_cast(&self, expr: Node<'u, BuiltinTraitExpr>) -> Result<RValue, EmissionFailure> {
        let to = expr
            .get()
            .base_
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let operand = expr.get().operand.get().must();
        let from = WithoutParentheses(operand)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        if from.unqualified_type().kind == SK::Array {
            let mut source = crate::compat::cpp_try!(self.glvalue(operand));
            source.untyped = true;
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(from));
            let value = crate::compat::cpp_try!(self.load(storage, &source));
            return self.reinterpret_bytes(&value, to);
        }
        let value = crate::compat::cpp_try!(self.operand(operand, ConversionContext::Operand));
        let value = crate::compat::cpp_try!(self.fit(&value, from));
        self.reinterpret_bytes(&value, to)
    }
    pub fn reinterpret_bytes(
        &self,
        value: &RValue,
        to: &'u Type,
    ) -> Result<RValue, EmissionFailure> {
        if value.r#type.is_vector()
            && crate::compat::cpp_try!(self.lowering_.storage_type(to.unqualified_type()))
                .is_vector()
        {
            return Ok(*value);
        }
        let mut storage: Place = crate::compat::zeroed::zeroed();
        storage.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Vector, value.r#type)
        ));
        storage.untyped = true;
        crate::compat::cpp_try!(self.store(value.r#type, value, &storage));
        let mut bytes: Place = crate::compat::zeroed::zeroed();
        bytes.storage = crate::compat::cpp_try!(self.address_of(&storage));
        bytes.untyped = true;
        let target = crate::compat::cpp_try!(self.lowering_.storage_type(to.unqualified_type()));
        self.load(target, &bytes)
    }
}

use super::token_kind_h::TokenKind;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn direct_vector_operation(
        &self,
        op: TokenKind,
        vector: &'u Type,
        (left, left_vector): (&RValue, bool),
        (right, right_vector): (&RValue, bool),
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        if !crate::compat::cpp_try!(self.lowering_.register_vector(vector)) {
            return Ok(false);
        }
        let lane = vector
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(lane, 0)) as u32;
        let floating = IsFloating(lane);
        if floating && SoftFloatOf(lane) != SoftFloat::None {
            return Ok(false);
        }
        let width = if bytes == 1 {
            0
        } else if bytes == 2 {
            1
        } else if bytes == 4 {
            2
        } else {
            3
        };
        let double_lane = u8::from(bytes == 8);
        let offset = |base: VectorOp, step: u8| VectorOp(base.0.wrapping_add(step));
        let form = match op {
            TokenKind::OP_PLUS => {
                if floating {
                    offset(VectorOp::Addps, double_lane)
                } else {
                    offset(VectorOp::Paddb, width)
                }
            }
            TokenKind::OP_MINUS => {
                if floating {
                    offset(VectorOp::Subps, double_lane)
                } else {
                    offset(VectorOp::Psubb, width)
                }
            }
            TokenKind::OP_STAR => {
                if !floating
                    && bytes != 2
                    && !(bytes == 4
                        && super::target_model_h::optimization_model(self.program_.target())
                            .packed_i32_multiply)
                {
                    return Ok(false);
                }
                if floating {
                    offset(VectorOp::Mulps, double_lane)
                } else if bytes == 4 {
                    VectorOp::Pmulld
                } else {
                    VectorOp::Pmullw
                }
            }
            TokenKind::OP_DIV => {
                if !floating {
                    return Ok(false);
                }
                offset(VectorOp::Divps, double_lane)
            }
            TokenKind::OP_AMP => VectorOp::Pand,
            TokenKind::OP_BOR => VectorOp::Por,
            TokenKind::OP_XOR => VectorOp::Pxor,
            _ => return Ok(false),
        };
        let mut a = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        let mut b = a;
        if !crate::compat::cpp_try!(self.whole_vectors(
            vector,
            (left, left_vector),
            (right, right_vector),
            &mut a,
            &mut b,
        )) {
            return Ok(false);
        }
        *result = crate::compat::cpp_try!(self.vector_instruction(
            form,
            Some(&a),
            Some(&b),
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        Ok(true)
    }
    pub fn direct_vector_compare(
        &self,
        op: TokenKind,
        vector: &'u Type,
        (left, left_vector): (&RValue, bool),
        (right, right_vector): (&RValue, bool),
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        if !crate::compat::cpp_try!(self.lowering_.register_vector(vector)) {
            return Ok(false);
        }
        let lane = vector
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(lane, 0)) as u32;
        let form;
        let mut swapped = op == TokenKind::OP_LT;
        let mut predicate = -1;
        if IsFloating(lane) {
            if SoftFloatOf(lane) != SoftFloat::None {
                return Ok(false);
            }
            form = if bytes == 8 {
                VectorOp::Cmppd
            } else {
                VectorOp::Cmpps
            };
            swapped = op == TokenKind::OP_GT || op == TokenKind::OP_GE;
            predicate = if op == TokenKind::OP_EQ {
                0
            } else if op == TokenKind::OP_NE {
                4
            } else if op == TokenKind::OP_LT || op == TokenKind::OP_GT {
                1
            } else {
                2
            };
        } else {
            let ordered = (op == TokenKind::OP_GT || op == TokenKind::OP_LT) && SignedLane(lane);
            if bytes == 8 || (op != TokenKind::OP_EQ && !ordered) {
                return Ok(false);
            }
            let width = if bytes == 1 {
                0
            } else if bytes == 2 {
                1
            } else {
                2
            };
            let base = if op == TokenKind::OP_EQ {
                VectorOp::Pcmpeqb
            } else {
                VectorOp::Pcmpgtb
            };
            form = VectorOp(base.0.wrapping_add(width));
        }
        let mut a = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        let mut b = a;
        if !crate::compat::cpp_try!(self.whole_vectors(
            vector,
            (left, left_vector),
            (right, right_vector),
            &mut a,
            &mut b,
        )) {
            return Ok(false);
        }
        *result = crate::compat::cpp_try!(self.vector_instruction(
            form,
            Some(if swapped { &b } else { &a }),
            Some(if swapped { &a } else { &b }),
            None,
            if predicate < 0 { -1 } else { predicate },
            IrType::scalar(IrKind::V128),
        ));
        Ok(true)
    }
    pub fn vector_scalar_form(
        &self,
        vector: &'u Type,
        from: &mut VectorOp,
    ) -> Result<bool, EmissionFailure> {
        if !crate::compat::cpp_try!(self.lowering_.register_vector(vector)) {
            return Ok(false);
        }
        match crate::compat::cpp_try!(
            self.lowering_
                .storage_type(vector.unqualified_type().element_type().must())
        )
        .kind()
        {
            IrKind::F32 => *from = VectorOp::Fromf32,
            IrKind::F64 => *from = VectorOp::Fromf64,
            IrKind::I32 | IrKind::U32 => *from = VectorOp::Fromi32,
            IrKind::I64 => *from = VectorOp::Fromi64,
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub fn spread_vector(
        &self,
        vector: &'u Type,
        from: VectorOp,
        scalar: &RValue,
    ) -> Result<RValue, EmissionFailure> {
        let mut value = crate::compat::cpp_try!(
            self.fit(scalar, vector.unqualified_type().element_type().must())
        );
        if value.r#type.kind() == IrKind::U32 {
            value = self.copy(IrType::scalar(IrKind::I32), &value)?;
        }
        let low = crate::compat::cpp_try!(self.vector_instruction(
            from,
            Some(&value),
            None,
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        match from {
            VectorOp::Fromf32 => self.vector_instruction(
                VectorOp::Shufps,
                Some(&low),
                Some(&low),
                None,
                0,
                IrType::scalar(IrKind::V128),
            ),
            VectorOp::Fromf64 => self.vector_instruction(
                VectorOp::Unpcklpd,
                Some(&low),
                Some(&low),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            ),
            VectorOp::Fromi32 => self.vector_instruction(
                VectorOp::Pshufd,
                Some(&low),
                None,
                None,
                0,
                IrType::scalar(IrKind::V128),
            ),
            _ => self.vector_instruction(
                VectorOp::Punpcklqdq,
                Some(&low),
                Some(&low),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            ),
        }
    }
    pub fn whole_vectors(
        &self,
        vector: &'u Type,
        (left, left_vector): (&RValue, bool),
        (right, right_vector): (&RValue, bool),
        a: &mut RValue,
        b: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        let mut from = VectorOp::Pzero;
        if !(left_vector && right_vector)
            && !crate::compat::cpp_try!(self.vector_scalar_form(vector, &mut from))
        {
            return Ok(false);
        }
        *a = if left_vector {
            *left
        } else {
            crate::compat::cpp_try!(self.spread_vector(vector, from, left))
        };
        *b = if right_vector {
            *right
        } else {
            crate::compat::cpp_try!(self.spread_vector(vector, from, right))
        };
        Ok(true)
    }
    pub fn direct_vector_shift(
        &self,
        op: TokenKind,
        vector: &'u Type,
        value: &RValue,
        count: &RValue,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        if !value.r#type.is_vector() || (op != TokenKind::OP_LSHIFT && op != TokenKind::OP_RSHIFT) {
            return Ok(false);
        }
        let lane = vector
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type();

        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(lane, 0));
        let arithmetic = op == TokenKind::OP_RSHIFT && SignedLane(lane);
        if bytes == 1 || (bytes == 8 && arithmetic) {
            return Ok(false);
        }
        let width = if bytes == 2 {
            0
        } else if bytes == 4 {
            1
        } else {
            2
        };
        let immediate = if op == TokenKind::OP_LSHIFT {
            VectorOp::Psllwi
        } else if arithmetic {
            VectorOp::Psrawi
        } else {
            VectorOp::Psrlwi
        };
        let general = if op == TokenKind::OP_LSHIFT {
            VectorOp::Psllw
        } else if arithmetic {
            VectorOp::Psraw
        } else {
            VectorOp::Psrlw
        };
        let mut literal = 0;
        if self.is_integer_literal(count, &mut literal) {
            if literal > 255 {
                return Ok(false);
            }
            *result = crate::compat::cpp_try!(self.vector_instruction(
                VectorOp(immediate.0.wrapping_add(width)),
                Some(value),
                None,
                None,
                literal as i32,
                IrType::scalar(IrKind::V128),
            ));
            return Ok(true);
        }
        let i32 = IrType::scalar(IrKind::I32);
        let amount = match count.r#type.kind() {
            IrKind::I32 => *count,
            IrKind::U32 => self.copy(i32, count)?,
            IrKind::I16 | IrKind::U16 => {
                crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i32, count))
            }
            IrKind::I64 => crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, i32, count)),
            _ => return Ok(false),
        };
        let wide = crate::compat::cpp_try!(self.vector_instruction(
            VectorOp::Fromi32,
            Some(&amount),
            None,
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        *result = crate::compat::cpp_try!(self.vector_instruction(
            VectorOp(general.0.wrapping_add(width)),
            Some(value),
            Some(&wide),
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        Ok(true)
    }
    pub fn direct_vector_list(
        &self,
        vector: &'u Type,
        list: Node<'u, BracedInitList>,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        if VectorListInput::new(self, vector, list).direct_small_vector_list(result)? {
            return Ok(true);
        }
        let lane = vector.unqualified_type().element_type().must();
        let mut from = VectorOp::Pzero;
        if list.elements.len() as u64 != vector.unqualified_type().bound
            || !crate::compat::cpp_try!(self.vector_scalar_form(vector, &mut from))
        {
            return Ok(false);
        }
        let floating = from == VectorOp::Fromf32 || from == VectorOp::Fromf64;
        let mut lanes = [RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        }; 4];
        let elements = list.get().elements.as_nodes();
        for (i, element) in elements.iter().enumerate() {
            let value = crate::compat::cpp_try!(
                self.operand(element.must(), ConversionContext::Initialization)
            );
            let mut value = crate::compat::cpp_try!(self.fit(&value, lane));
            if value.r#type.kind() == IrKind::U32 {
                value = self.copy(IrType::scalar(IrKind::I32), &value)?;
            }
            lanes[i] = crate::compat::cpp_try!(self.vector_instruction(
                from,
                Some(&value),
                None,
                None,
                -1,
                IrType::scalar(IrKind::V128),
            ));
        }
        if elements.len() == 2 {
            *result = crate::compat::cpp_try!(self.vector_instruction(
                if floating {
                    VectorOp::Unpcklpd
                } else {
                    VectorOp::Punpcklqdq
                },
                Some(&lanes[0]),
                Some(&lanes[1]),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            ));
            return Ok(true);
        }
        let pairs = if floating {
            VectorOp::Unpcklps
        } else {
            VectorOp::Punpckldq
        };
        let low = crate::compat::cpp_try!(self.vector_instruction(
            pairs,
            Some(&lanes[0]),
            Some(&lanes[1]),
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        let high = crate::compat::cpp_try!(self.vector_instruction(
            pairs,
            Some(&lanes[2]),
            Some(&lanes[3]),
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        *result = crate::compat::cpp_try!(self.vector_instruction(
            if floating {
                VectorOp::Movlhps
            } else {
                VectorOp::Punpcklqdq
            },
            Some(&low),
            Some(&high),
            None,
            -1,
            IrType::scalar(IrKind::V128),
        ));
        Ok(true)
    }
    #[inline(never)]
    pub fn direct_vector_lane(
        &self,
        expr: Node<'u, SubscriptExpr>,
        result: &mut RValue,
    ) -> Result<bool, EmissionFailure> {
        let base = WithoutParentheses(expr.get().base.get().must());
        let vector = base.get().facts.get().must().r#type.get().must();
        let expr_type = expr.get().base_.facts.get().must().r#type.get().must();
        if vector.unqualified_type().kind != SK::Vector
            || !crate::compat::cpp_try!(self.lowering_.register_vector(vector))
            || (vector.cv | expr_type.cv) & kVolatile != 0
        {
            return Ok(false);
        }
        let position = WithoutParentheses(expr.get().index.get().must());
        if position.kind != ExprKind::Literal {
            return Ok(false);
        }
        let lane = crate::compat::cpp_try!(self.lowering_.storage_type(expr_type));
        let kind = lane.kind();
        let bound = vector.unqualified_type().bound;
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(expr_type, 0));
        if bytes < 4 {
            return Ok(false);
        }
        let mut index = 0;
        let position = crate::compat::cpp_try!(self.rvalue(position));
        if !self.is_integer_literal(&position, &mut index) || index >= bound {
            return Ok(false);
        }
        let at = index as i32;
        let lanes_floating = kind == IrKind::F64;
        let mut value = crate::compat::cpp_try!(self.rvalue(base));
        if at != 0 {
            if bytes == 4 {
                value = crate::compat::cpp_try!(self.vector_instruction(
                    VectorOp::Pshufd,
                    Some(&value),
                    None,
                    None,
                    at,
                    IrType::scalar(IrKind::V128),
                ));
            } else {
                value = crate::compat::cpp_try!(self.vector_instruction(
                    if lanes_floating {
                        VectorOp::Unpckhpd
                    } else {
                        VectorOp::Punpckhqdq
                    },
                    Some(&value),
                    Some(&value),
                    None,
                    -1,
                    IrType::scalar(IrKind::V128),
                ));
            }
        }
        let to = if kind == IrKind::F32 {
            VectorOp::Tof32
        } else if kind == IrKind::F64 {
            VectorOp::Tof64
        } else if bytes == 4 {
            VectorOp::Toi32
        } else {
            VectorOp::Toi64
        };
        let extracted = if kind == IrKind::U32 {
            IrType::scalar(IrKind::I32)
        } else {
            lane
        };
        *result = crate::compat::cpp_try!(self.vector_instruction(
            to,
            Some(&value),
            None,
            None,
            -1,
            extracted,
        ));
        if kind == IrKind::U32 {
            *result = self.copy(lane, result)?;
        }
        Ok(true)
    }
}

use super::ast_expressions_h::CallExpr;
use super::function_records_h::Intrinsic;
use super::lowir_local_kinds_h::BlockKind;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn shift_vector_bytes(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        let i64 = IrType::scalar(IrKind::I64);
        let i8 = IrType::scalar(IrKind::I8);
        let facts = expr.get().base_.facts.get().must();
        let vector = facts.r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let operand_value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let runtime = (facts.value() >> 16 & 1) != 0;
        let bytes = facts.value() >> 8 & 0xff;
        let left = kind == Intrinsic::VectorShiftLeftBytes;
        if !runtime && operand_value.r#type.is_vector() {
            crate::compat::cpp_try!(self.discard(args[1].must()));
            return self.vector_instruction(
                if left {
                    VectorOp::Pslldq
                } else {
                    VectorOp::Psrldq
                },
                Some(&operand_value),
                None,
                None,
                bytes as i32,
                IrType::scalar(IrKind::V128),
            );
        }
        let mut count = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if runtime {
            let bits =
                crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
            let three = crate::compat::cpp_try!(self.integer(bits.r#type, 3));
            let shifted =
                crate::compat::cpp_try!(self.binary(BinaryOp::UShr, bits.r#type, &bits, &three, 0));
            count = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i64, &shifted));
        } else {
            crate::compat::cpp_try!(self.discard(args[1].must()));
        }
        if runtime && operand_value.r#type.is_vector() && self.lowering_.host_objects() {
            let count = crate::compat::cpp_try!(self.convert_op(
                ConvertOp::Trunc,
                IrType::scalar(IrKind::I32),
                &count
            ));
            return self.deferred_vector(
                if left {
                    VectorOp::Pslldq
                } else {
                    VectorOp::Psrldq
                },
                &operand_value,
                &operand_value,
                &count,
            );
        }
        let source = crate::compat::cpp_try!(self.vector_storage(&operand_value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..16u64 {
            if !runtime
                && (if left {
                    i < bytes
                } else {
                    i.wrapping_add(bytes) >= 16
                })
            {
                continue;
            }
            let mut offset = crate::compat::cpp_try!(self.integer(
                i64,
                if left {
                    i.wrapping_sub(bytes)
                } else {
                    i.wrapping_add(bytes)
                },
            ));
            let mut valid = count;
            if runtime {
                let limit =
                    crate::compat::cpp_try!(self.integer(i64, if left { i } else { 16 - i }));
                valid = crate::compat::cpp_try!(self.compare(
                    if left {
                        ComparePredicate::Ule
                    } else {
                        ComparePredicate::Ult
                    },
                    i64,
                    &count,
                    &limit,
                ));
                let position = crate::compat::cpp_try!(self.integer(i64, i));
                offset = crate::compat::cpp_try!(self.binary(
                    if left { BinaryOp::Sub } else { BinaryOp::Add },
                    i64,
                    &position,
                    &count,
                    0,
                ));
                let mask = crate::compat::cpp_try!(self.integer(i64, 15));
                offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, &offset, &mask, 0));
            }
            let mut byte: Place = crate::compat::zeroed::zeroed();
            byte.storage =
                crate::compat::cpp_try!(self.index(i8, IPK_FIELD.0, source, &offset)).value;
            let mut value = crate::compat::cpp_try!(self.load(i8, &byte));
            if runtime {
                let valid = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, i8, &valid));
                value = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i8, &value, &valid, 0));
            }
            let offset = crate::compat::cpp_try!(self.integer(i64, i));
            byte.storage = crate::compat::cpp_try!(self.index(i8, IPK_FIELD.0, out, &offset)).value;
            crate::compat::cpp_try!(self.store(i8, &value, &byte));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn truncate_vector(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let arg0 = expr.get().arguments.get(0).must().get().must();
        let argument = WithoutParentheses(arg0).get().facts.get().must();
        let from = match argument.conversion.borrow() {
            Some(conversion) => conversion.result.borrow().must(),
            None => argument.r#type.get().must(),
        }
        .unqualified_type();
        let to = expr.get().base_.facts.get().must().r#type.get().must();
        let value = crate::compat::cpp_try!(self.operand(arg0, ConversionContext::Argument));
        if value.r#type.is_vector() {
            return self.vector_instruction(
                VectorOp::Cvttps2dq,
                Some(&value),
                None,
                None,
                -1,
                IrType::scalar(IrKind::V128),
            );
        }
        let source = crate::compat::cpp_try!(self.vector_storage(&value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(to, &mut slot));
        for i in 0..4 {
            let lane = crate::compat::cpp_try!(self.vector_lane(source, from, i));
            let value = crate::compat::cpp_try!(self.convert_op(
                ConvertOp::FPToSI,
                IrType::scalar(IrKind::I32),
                &lane,
            ));
            crate::compat::cpp_try!(self.set_vector_lane(out, to, i, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(to));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn vector_sign_mask(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let arg0 = expr.get().arguments.get(0).must().get().must();
        let argument = WithoutParentheses(arg0).get().facts.get().must();
        let vector = match argument.conversion.borrow() {
            Some(conversion) => conversion.result.borrow().must(),
            None => argument.r#type.get().must(),
        }
        .unqualified_type();
        let value = crate::compat::cpp_try!(self.operand(arg0, ConversionContext::Argument));
        let i32 = IrType::scalar(IrKind::I32);
        if value.r#type.is_vector() {
            return self.vector_instruction(
                if vector.bound == 16 {
                    VectorOp::Pmovmskb
                } else if vector.bound == 4 {
                    VectorOp::Movmskps
                } else {
                    VectorOp::Movmskpd
                },
                Some(&value),
                None,
                None,
                -1,
                i32,
            );
        }
        let source = crate::compat::cpp_try!(self.vector_storage(&value));
        let bytes = vector.bound == 16;
        let lane_bytes = if bytes {
            1
        } else if vector.bound == 4 {
            4
        } else {
            8
        };
        let bits_type = IrType::scalar(if lane_bytes == 8 {
            IrKind::I64
        } else {
            IrKind::I32
        });
        let mut result = crate::compat::cpp_try!(self.integer(i32, 0));
        for i in 0..vector.bound {
            let bits = if bytes {
                let lane = crate::compat::cpp_try!(self.vector_lane(source, vector, i));
                crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i32, &lane))
            } else {
                let mut lane: Place = crate::compat::zeroed::zeroed();
                let offset = crate::compat::cpp_try!(
                    self.integer(IrType::scalar(IrKind::I64), i.wrapping_mul(lane_bytes))
                );
                lane.storage = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    IPK_FIELD.0,
                    source,
                    &offset,
                ))
                .value;
                lane.untyped = true;
                crate::compat::cpp_try!(self.load(bits_type, &lane))
            };
            let amount = crate::compat::cpp_try!(self.integer(bits_type, lane_bytes * 8 - 1));
            let mut sign =
                crate::compat::cpp_try!(self.binary(BinaryOp::UShr, bits_type, &bits, &amount, 0));
            if bits_type != i32 {
                sign = crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, i32, &sign));
            }
            let amount = crate::compat::cpp_try!(self.integer(i32, i));
            let shifted =
                crate::compat::cpp_try!(self.binary(BinaryOp::Shl, i32, &sign, &amount, 0));
            result = crate::compat::cpp_try!(self.binary(BinaryOp::Or, i32, &result, &shifted, 0));
        }
        Ok(result)
    }
    #[inline(never)]
    pub fn vector_byte_minmax(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let vector = facts.r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let first_value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let second_value =
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        let maximum = (facts.value() >> 8 & 1) != 0;
        if first_value.r#type.is_vector() {
            return self.vector_instruction(
                if maximum {
                    VectorOp::Pmaxub
                } else {
                    VectorOp::Pminub
                },
                Some(&first_value),
                Some(&second_value),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            );
        }
        let first = crate::compat::cpp_try!(self.vector_storage(&first_value));
        let second = crate::compat::cpp_try!(self.vector_storage(&second_value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..16 {
            let a = crate::compat::cpp_try!(self.vector_lane(first, vector, i));
            let b = crate::compat::cpp_try!(self.vector_lane(second, vector, i));
            let first_wins = crate::compat::cpp_try!(self.compare(
                if maximum {
                    ComparePredicate::Ugt
                } else {
                    ComparePredicate::Ult
                },
                a.r#type,
                &a,
                &b,
            ));
            let mut choice = make_instruction(Opcode::Select, a.r#type);
            choice.ops[0] = first_wins.value;
            choice.ops[1] = a.value;
            choice.ops[2] = b.value;
            let mut selected = a;
            selected.value = crate::compat::cpp_try!(self.emit_value(choice, a.r#type));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &selected));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn permute_vector(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let result = facts.r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let operand = WithoutParentheses(args[0].must());
        let vector = operand
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let indexed = facts.value() >> 8 != 0;
        let paired = indexed || args.len() == 3;
        let mask_type = if indexed {
            None
        } else {
            Some(
                WithoutParentheses(args[if paired { 2 } else { 1 }].must())
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type(),
            )
        };
        let value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let first = crate::compat::cpp_try!(self.vector_storage(&value));
        let second = if paired {
            let value =
                crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
            crate::compat::cpp_try!(self.vector_storage(&value))
        } else {
            first
        };
        let mask = if indexed {
            Value::none()
        } else {
            let value = crate::compat::cpp_try!(self.operand(
                args[if paired { 2 } else { 1 }].must(),
                ConversionContext::Argument
            ));
            crate::compat::cpp_try!(self.vector_storage(&value))
        };
        let i64 = IrType::scalar(IrKind::I64);
        let index_type = self
            .lowering_
            .unit_graph()
            .types
            .fundamental_ref(FundamentalType::LongInt)
            .must();
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(result, &mut slot));
        for i in 0..result.bound {
            if indexed {
                let lane = args[(i + 2) as usize]
                    .must()
                    .get()
                    .facts
                    .get()
                    .must()
                    .value();
                if lane != u64::MAX {
                    let value = crate::compat::cpp_try!(self.vector_lane(
                        if lane < vector.bound { first } else { second },
                        vector,
                        lane % vector.bound,
                    ));
                    crate::compat::cpp_try!(self.set_vector_lane(out, result, i, &value));
                }
                continue;
            }
            let mask_type = mask_type.must();
            let value = crate::compat::cpp_try!(self.vector_lane(mask, mask_type, i));
            let mut selected = crate::compat::cpp_try!(self.convert(
                &value,
                mask_type.element_type().must(),
                index_type,
                ConversionContext::Cast,
                false,
            ));
            let mask = crate::compat::cpp_try!(
                self.integer(
                    i64,
                    vector
                        .bound
                        .wrapping_mul(if paired { 2 } else { 1 })
                        .wrapping_sub(1),
                )
            );
            selected =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, &selected, &mask, 0));
            let mut source = first;
            if paired {
                let mut choice = make_instruction(Opcode::Select, self.program_.pointer_type());
                let bound = crate::compat::cpp_try!(self.integer(i64, vector.bound));
                choice.ops[0] = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Ult,
                    i64,
                    &selected,
                    &bound,
                ))
                .value;
                choice.ops[1] = first;
                choice.ops[2] = second;
                source = crate::compat::cpp_try!(self.emit_value(choice, choice.r#type));
            }
            let mask = crate::compat::cpp_try!(self.integer(i64, vector.bound.wrapping_sub(1)));
            selected =
                crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, &selected, &mask, 0));
            let element = vector.element_type().must();
            let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
            let size = crate::compat::cpp_try!(self.integer(i64, size));
            let offset =
                crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &selected, &size, 0));
            let mut lane: Place = crate::compat::zeroed::zeroed();
            lane.storage = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                IPK_FIELD.0,
                source,
                &offset,
            ))
            .value;
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
            let value = crate::compat::cpp_try!(self.load(storage, &lane));
            crate::compat::cpp_try!(self.set_vector_lane(out, result, i, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(result));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn pack_vector(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let result = facts.r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let argument = WithoutParentheses(args[0].must()).get().facts.get().must();
        let input = match argument.conversion.borrow() {
            Some(conversion) => conversion.result.borrow().must(),
            None => argument.r#type.get().must(),
        }
        .unqualified_type();
        let a_value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let b_value =
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        let variant = facts.value() >> 8;
        if a_value.r#type.is_vector() {
            return self.vector_instruction(
                if variant == 0 {
                    VectorOp::Packuswb
                } else if variant == 1 {
                    VectorOp::Packsswb
                } else if variant == 2 {
                    VectorOp::Packssdw
                } else {
                    VectorOp::Packusdw
                },
                Some(&a_value),
                Some(&b_value),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            );
        }
        let a = crate::compat::cpp_try!(self.vector_storage(&a_value));
        let b = crate::compat::cpp_try!(self.vector_storage(&b_value));
        let minimum = if variant == 0 || variant == 3 {
            0i64
        } else if variant == 1 {
            -128
        } else {
            -32768
        };
        let maximum = if variant == 0 {
            255i64
        } else if variant == 1 {
            127
        } else if variant == 2 {
            32767
        } else {
            65535
        };
        let lane =
            crate::compat::cpp_try!(self.lowering_.storage_type(input.element_type().must()));
        let narrowed =
            crate::compat::cpp_try!(self.lowering_.storage_type(result.element_type().must()));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(result, &mut slot));
        for i in 0..result.bound {
            let mut value = crate::compat::cpp_try!(self.vector_lane(
                if i < input.bound { a } else { b },
                input,
                i % input.bound,
            ));
            for side in 0..2 {
                let bound = crate::compat::cpp_try!(
                    self.integer(lane, (if side == 0 { minimum } else { maximum }) as u64)
                );
                let outside = crate::compat::cpp_try!(self.compare(
                    if side == 0 {
                        ComparePredicate::Lt
                    } else {
                        ComparePredicate::Gt
                    },
                    lane,
                    &value,
                    &bound,
                ));
                let mut choice = make_instruction(Opcode::Select, lane);
                choice.ops[0] = outside.value;
                choice.ops[1] = bound.value;
                choice.ops[2] = value.value;
                value.value = crate::compat::cpp_try!(self.emit_value(choice, lane));
            }
            let value =
                crate::compat::cpp_try!(self.convert_op(ConvertOp::Trunc, narrowed, &value));
            crate::compat::cpp_try!(self.set_vector_lane(out, result, i, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(result));
        self.load(storage, &place)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn numeric_minmax(
        &self,
        lane: &'u Type,
        first: &RValue,
        second: &RValue,
        maximum: bool,
    ) -> Result<RValue, EmissionFailure> {
        let signed_lane = SignedLane(lane);
        let predicate = if maximum {
            if signed_lane {
                ComparePredicate::Gt
            } else {
                ComparePredicate::Ugt
            }
        } else if signed_lane {
            ComparePredicate::Lt
        } else {
            ComparePredicate::Ult
        };
        let soft = SoftFloatOf(lane);
        let ordered = |this: &Self,
                       relation: ComparePredicate,
                       x: &RValue,
                       y: &RValue|
         -> Result<RValue, EmissionFailure> {
            if soft != SoftFloat::None {
                this.soft_compare(relation, soft, x, y)
            } else {
                this.compare(relation, x.r#type, x, y)
            }
        };
        if !IsFloating(lane) && first.r#type.kind() != IrKind::I128 {
            let mut choice = make_instruction(Opcode::Select, first.r#type);
            choice.ops[0] = crate::compat::cpp_try!(ordered(self, predicate, first, second)).value;
            choice.ops[1] = first.value;
            choice.ops[2] = second.value;
            let mut result = *first;
            result.value = crate::compat::cpp_try!(self.emit_value(choice, first.r#type));
            return Ok(result);
        }
        let mut best: Place = crate::compat::zeroed::zeroed();
        best.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Vector, first.r#type)
        ));
        crate::compat::cpp_try!(self.store(first.r#type, first, &best));
        let take = crate::compat::cpp_try!(self.new_block(BlockKind::VectorTake));
        let join = crate::compat::cpp_try!(self.new_block(BlockKind::VectorJoin));
        if IsFloating(lane) {
            let unordered = crate::compat::cpp_try!(self.new_block(BlockKind::VectorUnordered));
            let compare_values = crate::compat::cpp_try!(self.new_block(BlockKind::VectorTake));
            let quiet = crate::compat::cpp_try!(self.new_block(BlockKind::VectorUnordered));
            let test = crate::compat::cpp_try!(ordered(self, ComparePredicate::Ne, first, first));
            crate::compat::cpp_try!(self.branch(&test, unordered, compare_values));
            crate::compat::cpp_try!(self.place(unordered));
            let test = crate::compat::cpp_try!(ordered(self, ComparePredicate::Ne, second, second));
            crate::compat::cpp_try!(self.branch(&test, quiet, take));
            crate::compat::cpp_try!(self.place(quiet));
            let value = crate::compat::cpp_try!(self.arithmetic_op(
                TokenKind::OP_PLUS.0 as u32,
                lane,
                first,
                second,
            ));
            crate::compat::cpp_try!(self.store(first.r#type, &value, &best));
            crate::compat::cpp_try!(self.jump(join));
            crate::compat::cpp_try!(self.place(compare_values));
        }
        let test = crate::compat::cpp_try!(ordered(self, predicate, second, first));
        crate::compat::cpp_try!(self.branch(&test, take, join));
        crate::compat::cpp_try!(self.place(take));
        crate::compat::cpp_try!(self.store(first.r#type, second, &best));
        crate::compat::cpp_try!(self.jump(join));
        crate::compat::cpp_try!(self.place(join));
        self.load(first.r#type, &best)
    }
    #[inline(never)]
    pub fn elementwise_minmax(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let ty = facts.r#type.get().must().unqualified_type();
        let vector = ty.kind == SK::Vector;
        let lane = if vector {
            ty.element_type().must().unqualified_type()
        } else {
            ty
        };
        if vector && ty.bound > kMaxUnrolledLanes {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"a vector operation on more than 64 lanes",
            ))
            .into());
        }
        let args = expr.get().arguments.as_nodes();
        let first =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let second =
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        let maximum = (facts.value() >> 8 & 1) != 0;
        if !vector {
            return self.numeric_minmax(lane, &first, &second, maximum);
        }
        let a = crate::compat::cpp_try!(self.vector_storage(&first));
        let b = crate::compat::cpp_try!(self.vector_storage(&second));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(ty, &mut slot));
        for i in 0..ty.bound {
            let second = crate::compat::cpp_try!(self.vector_lane(b, ty, i));
            let first = crate::compat::cpp_try!(self.vector_lane(a, ty, i));
            let best = crate::compat::cpp_try!(self.numeric_minmax(lane, &first, &second, maximum));
            crate::compat::cpp_try!(self.set_vector_lane(out, ty, i, &best));
        }
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        self.load(storage, &result)
    }
    #[inline(never)]
    pub fn vector_andnot(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let vector = expr.get().base_.facts.get().must().r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let a_value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let b_value =
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        if a_value.r#type.is_vector() {
            return self.vector_instruction(
                VectorOp::Pandn,
                Some(&a_value),
                Some(&b_value),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            );
        }
        let a = crate::compat::cpp_try!(self.vector_storage(&a_value));
        let b = crate::compat::cpp_try!(self.vector_storage(&b_value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..vector.bound {
            let lane = crate::compat::cpp_try!(self.vector_lane(a, vector, i));
            let x = crate::compat::cpp_try!(self.unary(UnaryOp::BitNot, &lane));
            let y = crate::compat::cpp_try!(self.vector_lane(b, vector, i));
            let value = crate::compat::cpp_try!(self.binary(BinaryOp::And, x.r#type, &x, &y, 0));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn unpack_vector(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let vector = facts.r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let first_value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let second_value =
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        let half = vector.unqualified_type().bound / 2;
        let start = if (facts.value() >> 8 & 1) != 0 {
            half
        } else {
            0
        };
        if first_value.r#type.is_vector() {
            let width = if half == 8 {
                0
            } else if half == 4 {
                1
            } else if half == 2 {
                2
            } else {
                3
            };
            let base = if start != 0 {
                VectorOp::Punpckhbw
            } else {
                VectorOp::Punpcklbw
            };
            return self.vector_instruction(
                VectorOp(base.0.wrapping_add(width)),
                Some(&first_value),
                Some(&second_value),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            );
        }
        let first = crate::compat::cpp_try!(self.vector_storage(&first_value));
        let second = crate::compat::cpp_try!(self.vector_storage(&second_value));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..half {
            let a = crate::compat::cpp_try!(self.vector_lane(first, vector, start.wrapping_add(i)));
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i.wrapping_mul(2), &a));
            let b =
                crate::compat::cpp_try!(self.vector_lane(second, vector, start.wrapping_add(i)));
            crate::compat::cpp_try!(self.set_vector_lane(
                out,
                vector,
                i.wrapping_mul(2).wrapping_add(1),
                &b,
            ));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    pub fn shift_vector_lanes(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let args = expr.get().arguments.as_nodes();
        let value = self.operand(args[0].must(), ConversionContext::Argument)?;
        let count = self.operand(args[1].must(), ConversionContext::Argument)?;
        let facts = expr.get().base_.facts.get().must();
        self.shift_lanes(
            facts.r#type.get().must(),
            &value,
            &count,
            (facts.value() >> 8 & 0xff) as u32 % 3,
        )
    }

    #[inline(never)]
    pub(super) fn shift_lanes(
        &self,
        vector: &'u Type,
        value: &RValue,
        count: &RValue,
        operation: u32,
    ) -> Result<RValue, EmissionFailure> {
        let vector = vector.unqualified_type();
        let bits = 128 / vector.bound;
        let count = *count;
        if value.r#type.is_vector() && !(bits == 64 && operation == 2) {
            let width = if bits == 16 {
                0
            } else if bits == 32 {
                1
            } else {
                2
            };
            let kinds = [VectorOp::Psllw, VectorOp::Psrlw, VectorOp::Psraw];
            let immediates = [VectorOp::Psllwi, VectorOp::Psrlwi, VectorOp::Psrawi];
            let mut literal = 0;
            if self.is_integer_literal(&count, &mut literal) && literal <= 255 {
                return self.vector_instruction(
                    VectorOp(immediates[operation as usize].0.wrapping_add(width)),
                    Some(value),
                    None,
                    None,
                    literal as i32,
                    IrType::scalar(IrKind::V128),
                );
            }
            let wide = crate::compat::cpp_try!(self.vector_instruction(
                VectorOp::Fromi32,
                Some(&count),
                None,
                None,
                -1,
                IrType::scalar(IrKind::V128),
            ));
            return self.vector_instruction(
                VectorOp(kinds[operation as usize].0.wrapping_add(width)),
                Some(value),
                Some(&wide),
                None,
                -1,
                IrType::scalar(IrKind::V128),
            );
        }
        let source = crate::compat::cpp_try!(self.vector_storage(value));
        let limit = crate::compat::cpp_try!(self.integer(count.r#type, bits));
        let valid = crate::compat::cpp_try!(self.compare(
            ComparePredicate::Ult,
            count.r#type,
            &count,
            &limit,
        ));
        let mut choice = make_instruction(Opcode::Select, count.r#type);
        choice.ops[0] = valid.value;
        choice.ops[1] = count.value;
        choice.ops[2] = crate::compat::cpp_try!(self.integer(count.r#type, bits - 1)).value;
        let mut safe = count;
        safe.value = crate::compat::cpp_try!(self.emit_value(choice, count.r#type));
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..vector.bound {
            let mut lane = crate::compat::cpp_try!(self.vector_lane(source, vector, i));
            let shift = if bits == 32 {
                safe
            } else {
                crate::compat::cpp_try!(self.convert_op(
                    if bits == 16 {
                        ConvertOp::Trunc
                    } else {
                        ConvertOp::ZExt
                    },
                    lane.r#type,
                    &safe,
                ))
            };
            lane = crate::compat::cpp_try!(self.binary(
                if operation == 0 {
                    BinaryOp::Shl
                } else if operation == 1 {
                    BinaryOp::UShr
                } else {
                    BinaryOp::Shr
                },
                lane.r#type,
                &lane,
                &shift,
                0,
            ));
            if operation != 2 {
                choice = make_instruction(Opcode::Select, lane.r#type);
                choice.ops[0] = valid.value;
                choice.ops[1] = lane.value;
                choice.ops[2] = crate::compat::cpp_try!(self.integer(lane.r#type, 0)).value;
                lane.value = crate::compat::cpp_try!(self.emit_value(choice, lane.r#type));
            }
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &lane));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn shuffle_vector(&self, expr: Node<'u, CallExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let vector = facts.r#type.get().must();
        let args = expr.get().arguments.as_nodes();
        let doubles = vector.bound == 2;
        let paired = args.len() == 3;
        let words = vector.bound == 8
            && vector.element_type().must().fundamental == FundamentalType::ShortInt;
        let masked = (facts.value() >> 18 & 1) != 0;
        let wide_dwords = vector.bound >= 8 && !words;
        let start = if words && (facts.value() >> 17 & 1) != 0 {
            4
        } else {
            0
        };
        let mask = if words || wide_dwords {
            3
        } else {
            vector.bound - 1
        };
        let first_value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let second_value = if paired {
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument))
        } else {
            first_value
        };
        let selector = args[if paired { 2 } else { 1 }].must();
        let runtime = (facts.value() >> 16 & 1) != 0;
        let op = if paired {
            if doubles {
                VectorOp::Shufpd
            } else {
                VectorOp::Shufps
            }
        } else if words {
            if start != 0 {
                VectorOp::Pshufhw
            } else {
                VectorOp::Pshuflw
            }
        } else {
            VectorOp::Pshufd
        };
        if !runtime && first_value.r#type.is_vector() {
            crate::compat::cpp_try!(self.discard(selector));
            return self.vector_instruction(
                op,
                Some(&first_value),
                if paired { Some(&second_value) } else { None },
                None,
                (facts.value() >> 8 & 0xff) as i32,
                IrType::scalar(IrKind::V128),
            );
        }
        let i64 = IrType::scalar(IrKind::I64);
        let mut count = RValue {
            value: Value::none(),
            r#type: IrType::scalar(IrKind::Void),
        };
        if runtime {
            let given =
                crate::compat::cpp_try!(self.operand(selector, ConversionContext::Argument));
            let guard = crate::compat::cpp_try!(
                self.lowering_
                    .source_immediate_guard()
                    .map_err(super::program_lowering_cpp::ReleaseFailure::from)
            );
            crate::compat::cpp_try!(self.builder_.call(
                IrType::scalar(IrKind::Void),
                Value::symbol(guard),
                std::slice::from_ref(&given.value),
                kNoId,
                0,
                0,
            ));
            count = crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i64, &given));
        } else {
            crate::compat::cpp_try!(self.discard(selector));
        }
        if runtime && first_value.r#type.is_vector() && self.lowering_.host_objects() {
            let count = crate::compat::cpp_try!(self.convert_op(
                ConvertOp::Trunc,
                IrType::scalar(IrKind::I32),
                &count
            ));
            return self.deferred_vector(op, &first_value, &second_value, &count);
        }
        let first = crate::compat::cpp_try!(self.vector_storage(&first_value));
        let second = if paired {
            crate::compat::cpp_try!(self.vector_storage(&second_value))
        } else {
            first
        };
        let merge = if masked {
            let value =
                crate::compat::cpp_try!(self.operand(args[2].must(), ConversionContext::Argument));
            crate::compat::cpp_try!(self.vector_storage(&value))
        } else {
            Value::none()
        };
        let lanes = if masked {
            let value =
                crate::compat::cpp_try!(self.operand(args[3].must(), ConversionContext::Argument));
            crate::compat::cpp_try!(self.convert_op(ConvertOp::ZExt, i64, &value))
        } else {
            RValue {
                value: Value::none(),
                r#type: IrType::scalar(IrKind::Void),
            }
        };
        let immediate = facts.value() >> 8 & 0xff;
        let mut slot = kNoId;
        let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
        for i in 0..vector.bound {
            if words && (i < start || i >= start + 4) {
                let value = crate::compat::cpp_try!(self.vector_lane(first, vector, i));
                crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &value));
                continue;
            }
            let half = if wide_dwords { i & !3 } else { start };
            let shift = (i - half) * (if doubles { 1 } else { 2 });
            let source = if paired && i >= vector.bound / 2 {
                second
            } else {
                first
            };
            let mut lane;
            if runtime {
                let shift = crate::compat::cpp_try!(self.integer(i64, shift));
                let mut offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::UShr, i64, &count, &shift, 0));
                let mask = crate::compat::cpp_try!(self.integer(i64, mask));
                offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, &offset, &mask, 0));
                if half != 0 {
                    let half = crate::compat::cpp_try!(self.integer(i64, half));
                    offset =
                        crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &offset, &half, 0));
                }
                let size = crate::compat::cpp_try!(
                    self.integer(i64, if wide_dwords { 4 } else { 16 / vector.bound })
                );
                offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &offset, &size, 0));
                let mut place: Place = crate::compat::zeroed::zeroed();
                place.storage = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    IPK_FIELD.0,
                    source,
                    &offset,
                ))
                .value;
                let storage = crate::compat::cpp_try!(
                    self.lowering_.storage_type(vector.element_type().must())
                );
                lane = crate::compat::cpp_try!(self.load(storage, &place));
            } else {
                lane = crate::compat::cpp_try!(self.vector_lane(
                    source,
                    vector,
                    half + (immediate >> shift & mask),
                ));
            }
            if masked {
                let bit = crate::compat::cpp_try!(self.integer(i64, 1u64 << i));
                let bit = crate::compat::cpp_try!(self.binary(BinaryOp::And, i64, &lanes, &bit, 0));
                let zero = crate::compat::cpp_try!(self.integer(i64, 0));
                let enabled =
                    crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &bit, &zero));
                let merge = crate::compat::cpp_try!(self.vector_lane(merge, vector, i));
                lane = crate::compat::cpp_try!(self.select_value(&enabled, &lane, &merge));
            }
            crate::compat::cpp_try!(self.set_vector_lane(out, vector, i, &lane));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::slot(slot);
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
    #[inline(never)]
    pub fn reduce_vector(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        let arg0 = expr.get().arguments.get(0).must().get().must();
        let vector = WithoutParentheses(arg0)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let lane = vector.element_type().must().unqualified_type();
        if vector.bound > kMaxUnrolledLanes {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"a vector operation on more than 64 lanes",
            ))
            .into());
        }
        let value = crate::compat::cpp_try!(self.operand(arg0, ConversionContext::Argument));
        let source = crate::compat::cpp_try!(self.vector_storage(&value));
        let mut result = crate::compat::cpp_try!(self.vector_lane(source, vector, 0));
        let is_signed = SignedLane(lane);
        let soft = SoftFloatOf(lane);
        let lanes_compare = |this: &Self,
                             predicate: ComparePredicate,
                             x: &RValue,
                             y: &RValue|
         -> Result<RValue, EmissionFailure> {
            if soft != SoftFloat::None {
                this.soft_compare(predicate, soft, x, y)
            } else {
                this.compare(predicate, x.r#type, x, y)
            }
        };
        for i in 1..vector.bound {
            let x = crate::compat::cpp_try!(self.vector_lane(source, vector, i));
            match kind {
                Intrinsic::ReduceAnd => {
                    result = crate::compat::cpp_try!(self.binary(
                        BinaryOp::And,
                        result.r#type,
                        &result,
                        &x,
                        0,
                    ))
                }
                Intrinsic::ReduceOr => {
                    result = crate::compat::cpp_try!(self.binary(
                        BinaryOp::Or,
                        result.r#type,
                        &result,
                        &x,
                        0,
                    ))
                }
                Intrinsic::ReduceXor => {
                    result = crate::compat::cpp_try!(self.binary(
                        BinaryOp::Xor,
                        result.r#type,
                        &result,
                        &x,
                        0,
                    ))
                }
                Intrinsic::ReduceAdd => {
                    result = crate::compat::cpp_try!(self.binary(
                        BinaryOp::Add,
                        result.r#type,
                        &result,
                        &x,
                        0,
                    ))
                }
                Intrinsic::ReduceMul => {
                    result = crate::compat::cpp_try!(self.binary(
                        BinaryOp::Mul,
                        result.r#type,
                        &result,
                        &x,
                        0,
                    ))
                }
                _ => {
                    let max = kind == Intrinsic::ReduceMax;
                    let mut best: Place = crate::compat::zeroed::zeroed();
                    best.storage = Value::slot(crate::compat::cpp_try!(
                        self.generated_slot(SlotKind::Vector, result.r#type)
                    ));
                    crate::compat::cpp_try!(self.store(result.r#type, &result, &best));
                    let predicate = if max {
                        if is_signed {
                            ComparePredicate::Gt
                        } else {
                            ComparePredicate::Ugt
                        }
                    } else if is_signed {
                        ComparePredicate::Lt
                    } else {
                        ComparePredicate::Ult
                    };
                    let take = crate::compat::cpp_try!(self.new_block(BlockKind::VectorTake));
                    let join = crate::compat::cpp_try!(self.new_block(BlockKind::VectorJoin));
                    if IsFloating(lane) {
                        let unordered =
                            crate::compat::cpp_try!(self.new_block(BlockKind::VectorUnordered));
                        let test =
                            crate::compat::cpp_try!(lanes_compare(self, predicate, &x, &result));
                        crate::compat::cpp_try!(self.branch(&test, take, unordered));
                        crate::compat::cpp_try!(self.place(unordered));
                        let test = crate::compat::cpp_try!(lanes_compare(
                            self,
                            ComparePredicate::Ne,
                            &result,
                            &result,
                        ));
                        crate::compat::cpp_try!(self.branch(&test, take, join));
                    } else {
                        let test =
                            crate::compat::cpp_try!(self.compare(predicate, x.r#type, &x, &result));
                        crate::compat::cpp_try!(self.branch(&test, take, join));
                    }
                    crate::compat::cpp_try!(self.place(take));
                    crate::compat::cpp_try!(self.store(result.r#type, &x, &best));
                    crate::compat::cpp_try!(self.jump(join));
                    crate::compat::cpp_try!(self.place(join));
                    result = crate::compat::cpp_try!(self.load(result.r#type, &best));
                }
            }
        }
        Ok(result)
    }
    #[inline(never)]
    pub fn vector_lanes(
        &self,
        expr: Node<'u, CallExpr>,
        kind: Intrinsic,
    ) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let selected = facts.value() >> 8 & 0xff;
        let run_time = (facts.value() >> 16 & 1) != 0;
        let args = expr.get().arguments.as_nodes();
        if kind == Intrinsic::VectorInit {
            let vector = facts.r#type.get().must().unqualified_type();
            let mut slot = kNoId;
            let out = crate::compat::cpp_try!(self.zeroed_vector(vector, &mut slot));
            let element = vector.element_type().must();
            for (i, arg) in args.iter().enumerate() {
                let value =
                    crate::compat::cpp_try!(self.operand(arg.must(), ConversionContext::Argument));
                let value = crate::compat::cpp_try!(self.fit(&value, element));
                crate::compat::cpp_try!(self.set_vector_lane(out, vector, i as u64, &value));
            }
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = Value::slot(slot);
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
            return self.load(storage, &place);
        }
        let written = WithoutParentheses(args[0].must());
        let argument = written.get().facts.get().must();
        let converted = if let Some(conversion) = argument.conversion.borrow() {
            conversion.result.borrow().must()
        } else {
            argument.r#type.get().must()
        };
        let vector = converted.unqualified_type();
        let value =
            crate::compat::cpp_try!(self.operand(args[0].must(), ConversionContext::Argument));
        let source = crate::compat::cpp_try!(self.vector_storage(&value));
        let element = vector.element_type().must();
        let lane_at = |this: &Self, selector: Node<'u, Expr>| -> Result<Place, EmissionFailure> {
            let i64 = IrType::scalar(IrKind::I64);
            let ty = this
                .lowering_
                .unit_graph()
                .types
                .fundamental_ref(FundamentalType::Int)
                .must();
            let value =
                crate::compat::cpp_try!(this.operand(selector, ConversionContext::Argument));
            let fit = crate::compat::cpp_try!(this.fit(&value, ty));
            let n = crate::compat::cpp_try!(this.convert_op(ConvertOp::SExt, i64, &fit));
            let mut lane: Place = crate::compat::zeroed::zeroed();
            let bound = crate::compat::cpp_try!(this.integer(i64, vector.bound - 1));
            let offset = crate::compat::cpp_try!(this.binary(BinaryOp::And, i64, &n, &bound, 0));
            let storage = crate::compat::cpp_try!(this.lowering_.storage_type(element));
            lane.storage =
                crate::compat::cpp_try!(this.index(storage, IPK_ARRAY_ELEMENT.0, source, &offset))
                    .value;
            Ok(lane)
        };
        if kind == Intrinsic::VectorExtract {
            if run_time {
                let lane = crate::compat::cpp_try!(lane_at(self, args[1].must()));
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
                return self.load(storage, &lane);
            }
            crate::compat::cpp_try!(self.discard(args[1].must()));
            return self.vector_lane(source, vector, selected);
        }
        let value =
            crate::compat::cpp_try!(self.operand(args[1].must(), ConversionContext::Argument));
        let value = crate::compat::cpp_try!(self.fit(&value, element));
        if run_time {
            let lane = crate::compat::cpp_try!(lane_at(self, args[2].must()));
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
            crate::compat::cpp_try!(self.store(storage, &value, &lane));
        } else {
            crate::compat::cpp_try!(self.discard(args[2].must()));
            crate::compat::cpp_try!(self.set_vector_lane(source, vector, selected, &value));
        }
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = source;
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(vector));
        self.load(storage, &place)
    }
}
