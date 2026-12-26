use super::fundamental_type_h::{FloatingRepresentationForTarget, FundamentalType};
use super::ir_symbol_model_h::{AggregateElement, AggregateShape};
use super::lowir_aggregate_shape_h::{merge_shape, scalar_element, shape};
use super::lowir_types_h::Type as IrType;
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{ProgramLowering, SoftFloat, SoftFloatOf, UnitLowering};
use super::semantic_types_h::{Type, TypeKind as SemanticKind};
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::is_aarch64;
use super::token_kind_h::TokenKind;
use crate::compat::node::Must as _;
use std::ptr;

impl ProgramLowering<'_> {
    pub(super) fn aarch64_member_pointer_pair(&self, ty: &Type) -> bool {
        let bare = ty.unqualified_type();
        bare.kind == SemanticKind::MemberPointer
            && bare.element_type().must().kind == SemanticKind::Function
            && is_aarch64(self.program_.target())
    }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn aggregate_shape_with(
        &self,
        ty: &'u Type,
        resolve_storage: &impl Fn(&Self, &'u Type) -> Result<IrType, SymbolFailure>,
    ) -> Result<AggregateShape, SymbolFailure> {
        let ty = ty.unqualified_type();
        if let Some(element) = ty.array_element() {
            let mut result =
                crate::compat::cpp_try!(self.aggregate_shape_with(element, resolve_storage));
            if result.element > AggregateElement::Mixed {
                if ty.bound > u64::from(u16::MAX / result.count) {
                    return Ok(shape(AggregateElement::Mixed, 0));
                }
                result.count = (u64::from(result.count) * ty.bound) as u16;
                if result.count == 0 {
                    return Ok(shape(AggregateElement::Empty, 0));
                }
            }
            return Ok(result);
        }
        if let Some(element) = ty.complex_element() {
            let mut result =
                crate::compat::cpp_try!(self.aggregate_shape_with(element, resolve_storage));
            let part = result;
            merge_shape(&mut result, part);
            return Ok(result);
        }
        let Some(class) = ty.class_entity() else {
            if self.aarch64_member_pointer_pair(ty) {
                return Ok(shape(AggregateElement::Mixed, 0));
            }
            // Either 16-bit format takes a vector register, as LLVM tells
            // homogeneous aggregates by their members' size.
            if is_aarch64(self.program_.target())
                && matches!(SoftFloatOf(ty), SoftFloat::Half | SoftFloat::BFloat)
            {
                return Ok(shape(AggregateElement::F16, 1));
            }
            if SoftFloatOf(ty) == SoftFloat::Quad
                || (ty.kind == SemanticKind::Fundamental
                    && FloatingRepresentationForTarget(ty.fundamental, ty.layout_flags.target())
                        == FundamentalType::Float128)
            {
                return Ok(shape(AggregateElement::F128, 1));
            }
            let element = scalar_element(crate::compat::cpp_try!(resolve_storage(self, ty)).kind());
            return Ok(shape(
                element,
                u16::from(element != AggregateElement::Mixed),
            ));
        };
        let cls = ptr::from_ref(class).cast();
        let known = self.aggregate_shapes_.find(cls);
        if known != PointerMap::kMissing {
            return Ok(shape(AggregateElement((known >> 16) as u8), known as u16));
        }
        let aarch64 = is_aarch64(self.program_.target());
        let mut result = shape(
            if class.dynamic.get() {
                AggregateElement::Mixed
            } else {
                AggregateElement::Empty
            },
            0,
        );
        let mut next_base = class.bases.get();
        while let Some(base) = next_base {
            let next = crate::compat::cpp_try!(
                self.aggregate_shape_with(base.entity().r#type.get().must(), resolve_storage,)
            );
            merge_shape(&mut result, next);
            next_base = base.next.get();
        }
        let mut next_member = class.members.get();
        while let Some(member) = next_member {
            if member.bit_field.get()
                && (member.width.get() == 0
                    || (!aarch64 && member.variable.get().must().name.get().is_null()))
            {
                next_member = member.next.get();
                continue;
            }
            let next = crate::compat::cpp_try!(self.aggregate_shape_with(
                member.variable.get().must().r#type.get().must(),
                resolve_storage,
            ));
            if aarch64 && class.key.get() == TokenKind::KW_UNION && result.element == next.element {
                result.count = result.count.max(next.count);
            } else {
                merge_shape(&mut result, next);
            }
            next_member = member.next.get();
        }
        crate::compat::cpp_try!(self.aggregate_shapes_.set(
            cls,
            (u32::from(result.element.0) << 16) | u32::from(result.count),
        ));
        Ok(result)
    }
}
