//! Translation of dev/src/lower/c_initializer_lowering.cpp.
#![forbid(unsafe_code)]

use super::aggregates_h::{IsSubaggregate, UnionListMemberRef};
use super::ast_expressions_h::{BracedInitList, Expr};
use super::c_initializer_h::{CInitializer, CInitializerFieldKind, CInitializerProjection};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::VariableEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    AddressPath, AddressPathRoot, BitField, ConversionContext, FunctionLowering, PathStep,
    PathStepKind, Place, RValue,
};
use super::ir_symbol_model_h::IPK_ARRAY_ELEMENT;
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{BinaryOp, ComparePredicate, Type as IrType, TypeKind as IrKind};
use super::pointer_map_h::PointerMap;
use super::semantic_types_h::{Type, TypeKind, kAtomic, kVolatile};
use super::token_kind_h::TokenKind;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node};
use crate::compat::vector;
use std::ptr;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn c_initialize(
        &self,
        plan: GraphRef<'u, CInitializer>,
        type_override: Option<&'u Type>,
        path: &AddressPath,
        cv: u8,
        location: u32,
        mut inherited: bool,
    ) -> Result<(), EmissionFailure> {
        let base_ty = type_override.unwrap_or_else(|| plan.get().r#type.get().must());
        let ty = self
            .lowering_
            .unit_graph()
            .types
            .qualified(base_ty, cv & kVolatile)?;
        inherited = inherited && !plan.starts_value.get();
        if !inherited && ty.cv & kAtomic != 0 && ty.kind == TypeKind::Class {
            self.initialize_c_atomic_padding(ty, path)?;
        }
        if let Some(value) = plan.get().value.node() {
            self.aggregate_single_item(ty, path, value, true, value.location)?;
            if plan.children.is_empty() && plan.projection == CInitializerProjection::None {
                return Ok(());
            }
            inherited = true;
        }
        if ty.kind != TypeKind::Array {
            return self.c_initialize_record(plan, ty, path, ty.cv, location, inherited);
        }
        if plan.has_spans {
            return self.c_initialize_spans(plan, ty, path, location, inherited);
        }
        let base = self.path_address(path)?;
        let step = self.element_step(ty.element_type().must(), location)?;
        let mut next = 0;
        for child in plan.get().array_children() {
            if !inherited && child.index > next {
                self.emit_array_omission(ty, base, next, Some(child.index - next), location)?;
            }
            self.path_steps_.push(step)?;
            {
                let at_index = self.path_steps_.len() - 1;
                self.path_steps_.update_at(at_index, |updated| {
                    updated.amount = child.index;
                });
            }
            self.c_initialize(
                child.initializer.handle().must(),
                None,
                path,
                ty.element_type().must().cv,
                location,
                inherited,
            )?;
            self.path_steps_.pop();
            next = child.limit;
        }
        if !inherited && next < ty.bound {
            self.emit_array_omission(ty, base, next, None, location)?;
        }
        Ok(())
    }

    fn c_initialize_spans(
        &self,
        plan: GraphRef<'u, CInitializer>,
        array: &'u Type,
        path: &AddressPath,
        location: u32,
        inherited: bool,
    ) -> Result<(), EmissionFailure> {
        let mut saved_values = PointerMap::new();
        let mut values = Vec::new();
        let base = self.path_address(path)?;
        let element = array.element_type().must();
        let step = self.element_step(element, location)?;
        let mut next = 0;
        for child in plan.get().array_children() {
            if !inherited && child.index > next {
                self.emit_array_omission(array, base, next, Some(child.index - next), location)?;
            }
            let child_init = child.initializer.handle().must();
            if child_init.repeat_value {
                let mut saved = saved_values.find(child_init.as_ptr().cast());
                if saved == PointerMap::kMissing {
                    saved = values.len() as u32;
                    let value = self.c_initializer_span_value(child_init, element, location)?;
                    vector::push(&mut values, value)?;
                    saved_values.set(child_init.as_ptr().cast(), saved)?;
                }
                self.store_initializer_span(
                    element,
                    base,
                    child.index,
                    child.limit,
                    &values[saved as usize],
                    location,
                )?;
            } else {
                self.path_steps_.push(step)?;
                {
                    let at_index = self.path_steps_.len() - 1;
                    self.path_steps_.update_at(at_index, |updated| {
                        updated.amount = child.index;
                    });
                }
                self.c_initialize(child_init, None, path, element.cv, location, inherited)?;
                self.path_steps_.pop();
            }
            next = child.limit;
        }
        if !inherited && next < array.bound {
            self.emit_array_omission(array, base, next, None, location)?;
        }
        match plan.projection {
            CInitializerProjection::Fields | CInitializerProjection::NestedFields => {
                self.c_initialize_field_spans(plan, array, base, location)
            }
            CInitializerProjection::Rectangles => {
                self.c_initialize_rectangles(plan, array, base, location)
            }
            CInitializerProjection::None => Ok(()),
        }
    }

    fn c_initializer_span_value(
        &self,
        initializer: GraphRef<'u, CInitializer>,
        element: &'u Type,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        if IsSubaggregate(element) {
            let storage = self.lowering_.storage_type(element)?;
            let slot = self.generated_slot(SlotKind::Tmpobj, storage)?;
            let path = AddressPath {
                root: AddressPathRoot::Storage,
                base: Value::slot(slot),
                first_step: self.path_steps_.len(),
            };
            let unqualified = initializer.get().r#type.get().must().unqualified_type();
            self.c_initialize(initializer, Some(unqualified), &path, 0, location, false)?;
            return Ok(RValue {
                value: self.path_address(&path)?,
                r#type: self.program_.pointer_type(),
            });
        }
        let mut value: Option<Node<'u, Expr>> = initializer.get().value.node();
        if let Some(expr) = value
            && let Some(list) = expr.downcast::<BracedInitList>()
        {
            let items = list.get().elements.as_nodes();
            value = if items.is_empty() { None } else { items[0] };
        }
        if let Some(value) = value {
            let operand = self.operand(value, ConversionContext::Initialization)?;
            self.fit(&operand, element)
        } else {
            self.zero_value(element)
        }
    }

    fn store_initializer_span(
        &self,
        element: &'u Type,
        base: Value,
        first: u64,
        limit: u64,
        value: &RValue,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        self.for_initializer_span(element, base, first, limit, location, |this, address| {
            this.store_initializer_value(element, value, address, location)
        })
    }

    fn store_initializer_value(
        &self,
        ty: &'u Type,
        value: &RValue,
        address: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if IsSubaggregate(ty) {
            if ty.cv & kVolatile != 0 {
                return self.copy_volatile_record(ty, value.value, address, false, true, location);
            }
            return self.copy_object(Some(ty), value.value, address, location);
        }
        let mut destination: Place = crate::compat::zeroed::zeroed();
        destination.storage = address;
        Self::qualify(&mut destination, ty);
        let storage = self.lowering_.storage_type(ty)?;
        self.store_initializer(storage, value, &destination)
    }

    fn for_initializer_span(
        &self,
        element: &'u Type,
        base: Value,
        first: u64,
        limit: u64,
        location: u32,
        mut put: impl FnMut(&Self, Value) -> Result<(), EmissionFailure>,
    ) -> Result<(), EmissionFailure> {
        if limit == first.wrapping_add(1) {
            let address = self.structured_element(base, element, first, location, false)?;
            return put(self, address);
        }
        let i64 = IrType::scalar(IrKind::I64);
        let mut cursor: Place = crate::compat::zeroed::zeroed();
        cursor.storage = Value::slot(self.generated_slot(SlotKind::ConstructorArrayIndex, i64)?);
        let first = self.integer(i64, first)?;
        self.store(i64, &first, &cursor)?;
        self.close_region()?;
        let condition = self.new_block(BlockKind::ConstructorArrayCond)?;
        let body = self.new_block(BlockKind::ConstructorArrayBody)?;
        let end = self.new_block(BlockKind::ConstructorArrayEnd)?;
        self.jump(condition)?;
        self.place(condition)?;
        let current = self.load(i64, &cursor)?;
        let limit = self.integer(i64, limit)?;
        let test = self.compare(ComparePredicate::Ult, i64, &current, &limit)?;
        self.branch(&test, body, end)?;
        self.place(body)?;
        let size = self.lowering_.size_of(element, location)?;
        let stride = self.integer(i64, size)?;
        let offset = self.binary(BinaryOp::Mul, i64, &current, &stride, 0)?;
        let address = self
            .index(
                IrType::scalar(IrKind::I8),
                IPK_ARRAY_ELEMENT.0,
                base,
                &offset,
            )?
            .value;
        put(self, address)?;
        let one = self.integer(i64, 1)?;
        let next = self.binary(BinaryOp::Add, i64, &current, &one, 0)?;
        self.store(i64, &next, &cursor)?;
        self.jump(condition)?;
        self.place(end)
    }

    fn c_initialize_field_spans(
        &self,
        plan: GraphRef<'u, CInitializer>,
        array: &'u Type,
        base: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let fields = CInitializer::field_spans(plan).unwrap_or(&[]);
        let element = array.element_type().must();
        for lane in fields {
            if lane.kind() != CInitializerFieldKind::Value {
                if lane.kind() == CInitializerFieldKind::ResetVariant {
                    let size = self.lowering_.size_of(lane.owner.get().must(), location)?;
                    for span in lane.spans() {
                        self.for_initializer_span(
                            element,
                            base,
                            span.index,
                            span.limit,
                            location,
                            |this, row| {
                                let address = this.field_address(row, lane.offset)?;
                                this.zero_bytes(address, size, 1)
                            },
                        )?;
                    }
                }
                continue;
            }
            let mut saved = PointerMap::new();
            let mut values = Vec::new();
            let variable = lane
                .member
                .get()
                .map(|m| m.variable.get_as::<VariableEntity>().must());
            let ty = lane.spans()[0].initializer.get().must().r#type.get().must();
            let has_bits = lane.member.get().is_some_and(|m| m.bit_field.get());
            let mut bits: BitField<'u> = crate::compat::zeroed::zeroed();
            let mut offset = lane.offset;
            if has_bits {
                bits = self.bit_field(variable.must(), location)?;
                offset = offset.wrapping_add(bits.unit_offset);
            } else if let Some(variable) = variable {
                offset = offset.wrapping_add(self.lowering_.member_offset(variable, location)?);
            }
            for span in lane.spans() {
                let span_init = span.initializer.handle().must();
                let mut index = saved.find(span_init.as_ptr().cast());
                if index == PointerMap::kMissing {
                    index = values.len() as u32;
                    let mut value = self.c_initializer_span_value(span_init, ty, location)?;
                    if has_bits {
                        value = self.to_unit(&bits, &value, ty)?;
                    }
                    vector::push(&mut values, value)?;
                    saved.set(span_init.as_ptr().cast(), index)?;
                }
                let value = values[index as usize];
                self.for_initializer_span(
                    element,
                    base,
                    span.index,
                    span.limit,
                    location,
                    |this, row| {
                        let address = this.field_address(row, offset)?;
                        if lane.through_union() {
                            this.mark_untyped(address)?;
                        }
                        if has_bits {
                            let mut unit: Place = crate::compat::zeroed::zeroed();
                            unit.storage = address;
                            unit.untyped = true;
                            Self::qualify(&mut unit, ty);
                            this.write_bit_field(&bits, &unit, &value, false)?;
                            Ok(())
                        } else {
                            this.store_initializer_value(ty, &value, address, location)
                        }
                    },
                )?;
            }
        }
        Ok(())
    }

    fn c_initialize_rectangles(
        &self,
        plan: GraphRef<'u, CInitializer>,
        array: &'u Type,
        base: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let row_type = array.element_type().must();
        let cell_type = row_type.element_type().must();
        let cell_size = self.lowering_.size_of(cell_type, location)?;
        let mut saved = PointerMap::new();
        let mut values = Vec::new();
        let rectangles = CInitializer::rectangles(plan).unwrap_or(&[]);
        for rectangle in rectangles {
            let rect_init = rectangle.initializer.handle().must();
            let mut entry = saved.find(rect_init.as_ptr().cast());
            if entry == PointerMap::kMissing {
                entry = values.len() as u32;
                let value = self.c_initializer_span_value(rect_init, cell_type, location)?;
                vector::push(&mut values, value)?;
                saved.set(rect_init.as_ptr().cast(), entry)?;
            }
            let value = values[entry as usize];
            if cell_size == 0 {
                continue;
            }
            if rectangle.column == 0 && rectangle.column_limit == row_type.bound {
                self.store_initializer_span(
                    cell_type,
                    base,
                    rectangle.row.wrapping_mul(row_type.bound),
                    rectangle.row_limit.wrapping_mul(row_type.bound),
                    &value,
                    location,
                )?;
                continue;
            }
            self.for_initializer_span(
                row_type,
                base,
                rectangle.row,
                rectangle.row_limit,
                location,
                |this, row| {
                    this.store_initializer_span(
                        cell_type,
                        row,
                        rectangle.column,
                        rectangle.column_limit,
                        &value,
                        location,
                    )
                },
            )?;
        }
        Ok(())
    }

    fn c_initialize_record(
        &self,
        plan: GraphRef<'u, CInitializer>,
        ty: &'u Type,
        path: &AddressPath,
        cv: u8,
        location: u32,
        inherited: bool,
    ) -> Result<(), EmissionFailure> {
        let record = ClassOfRef(ty).must();
        let variant = record.key.get() == TokenKind::KW_UNION;
        let children = plan.get().record_children();
        let mut child_index = 0usize;
        let selected = if variant {
            if child_index == children.len() {
                UnionListMemberRef(record, true)
            } else {
                children[child_index].member.get()
            }
        } else {
            None
        };
        let saved_limit = self.bit_limit_.get();
        {
            let stored = if inherited { 0 } else { u64::MAX };
            self.bit_limit_.set(stored);
        }
        self.bit_unit_.set(0);
        self.bit_high_.set(self.bit_unit_.get());
        let mut member_opt = record.members.get();
        while let Some(member) = member_opt {
            let variable_ref = member.variable.handle().must().cast::<VariableEntity>();
            let variable = variable_ref.get();
            if (member.bit_field.get() && variable.base.name.get().is_null())
                || selected.is_some_and(|sel| !ptr::eq(member, sel))
            {
                member_opt = member.next.get();
                continue;
            }
            let child = if child_index < children.len()
                && children[child_index]
                    .member
                    .get()
                    .is_some_and(|m| ptr::eq(m, member))
            {
                let child = children[child_index].initializer.handle();
                child_index += 1;
                child
            } else {
                None
            };
            if child.is_none() && inherited {
                member_opt = member.next.get();
                continue;
            }
            if member.bit_field.get() {
                let mut value: Option<Node<'u, Expr>> = child.and_then(|c| c.get().value.node());
                if let Some(expr) = value
                    && let Some(list) = expr.downcast::<BracedInitList>()
                {
                    let items = list.get().elements.as_nodes();
                    value = if items.is_empty() { None } else { items[0] };
                }
                self.initialize_bit_field((member, variable), path, value, true, location, cv)?;
            } else {
                let offset = self.lowering_.member_offset(variable, location)?;
                self.path_steps_.push(PathStep {
                    kind: PathStepKind::Field,
                    amount: offset,
                    element: IrType::scalar(IrKind::Void),
                    size: 0,
                    untyped: Self::through_union(variable_ref, Some(record)),
                })?;
                if let Some(child) = child {
                    self.c_initialize(child, None, path, cv, location, inherited)?;
                } else {
                    let mut none = 0;
                    let ty = self
                        .lowering_
                        .unit_graph()
                        .types
                        .qualified(variable.base.r#type.get().must(), cv & kVolatile)?;
                    self.aggregate_item(ty, path, None, &mut none, true, location)?;
                }
                self.path_steps_.pop();
                self.bit_unit_.set(0);
            }
            {
                let stored = self.member_end_bits(member, location)?;
                self.bit_high_.set(stored);
            }
            if variant {
                break;
            }
            member_opt = member.next.get();
        }
        self.bit_unit_.set(0);
        self.bit_limit_.set(saved_limit);
        Ok(())
    }
}
