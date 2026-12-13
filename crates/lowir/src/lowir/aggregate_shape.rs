//! Translation of dev/src/lowir/aggregate_shape.h.
use super::ir_symbol_model_h::{AggregateElement, AggregateShape};
use super::lowir_types_h::TypeKind;

pub fn shape(element: AggregateElement, count: u16) -> AggregateShape {
    AggregateShape {
        element,
        count,
        reserved: 0,
    }
}

pub fn scalar_element(kind: TypeKind) -> AggregateElement {
    match kind {
        TypeKind::I1 => AggregateElement::I1,
        TypeKind::I8 => AggregateElement::I8,
        TypeKind::U8 => AggregateElement::U8,
        TypeKind::I16 => AggregateElement::I16,
        TypeKind::U16 => AggregateElement::U16,
        TypeKind::I32 => AggregateElement::I32,
        TypeKind::U32 => AggregateElement::U32,
        TypeKind::I64 => AggregateElement::I64,
        TypeKind::I128 => AggregateElement::I128,
        TypeKind::F32 => AggregateElement::F32,
        TypeKind::F64 => AggregateElement::F64,
        TypeKind::Ptr => AggregateElement::Pointer,
        TypeKind::V128 => AggregateElement::Vector128,
        _ => AggregateElement::Mixed,
    }
}

pub fn merge_shape(result: &mut AggregateShape, next: AggregateShape) {
    if next.element == AggregateElement::Empty {
        return;
    }
    if result.element == AggregateElement::Empty {
        *result = next;
    } else if result.element != next.element
        || u32::from(result.count) + u32::from(next.count) > u32::from(u16::MAX)
    {
        *result = shape(AggregateElement::Mixed, 0);
    } else if result.element != AggregateElement::Mixed {
        result.count += next.count;
    }
}
