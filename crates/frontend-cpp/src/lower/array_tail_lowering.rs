//! Translation of dev/src/lower/array_tail_lowering.cpp.
#![forbid(unsafe_code)]

use super::aggregate_lowering_cpp::{ArrayTailInput, ArrayTailWork};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::Place;
use super::lowir_instruction_h::Value;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{BinaryOp, ComparePredicate, Type as IrType, TypeKind as IrKind};
use super::semantic_types_h::{Type, TypeKind, kAtomic, kVolatile};
use crate::compat::{cpp_try, node::Must as _};

fn PlainZeroChild<'a>(depth: u32, typ: impl FnOnce() -> &'a Type) -> bool {
    depth <= 64 && PlainZeroStorage(typ(), depth)
}

fn PlainZeroStorage(ty: &Type, depth: u32) -> bool {
    if ty.is_reference() || ty.cv & (kVolatile | kAtomic) != 0 {
        return false;
    }
    if ty.kind == TypeKind::Array {
        return PlainZeroChild(depth.wrapping_add(1), || ty.array_element().must());
    }
    let ty = ty.unqualified_type();
    if ty.kind != TypeKind::Class || ty.entity.is_null() {
        return true;
    }
    let cls = ty.class_entity().must();
    let mut base = cls.bases.get();
    while let Some(link) = base {
        let typ = &link.entity().r#type;
        if !PlainZeroChild(depth.wrapping_add(1), || typ.get().must()) {
            return false;
        }
        base = link.next.get();
    }
    let mut member = cls.members.get();
    while let Some(link) = member {
        let typ = &link.variable.get().must().r#type;
        if !PlainZeroChild(depth.wrapping_add(1), || typ.get().must()) {
            return false;
        }
        member = link.next.get();
    }
    true
}

fn LeafCount(mut ty: &Type) -> u64 {
    let mut count: u64 = 1;
    while let Some(element) = ty.array_element() {
        count = count.wrapping_mul(ty.bound);
        ty = element;
    }
    count
}

impl<'p, 'a, 'u> ArrayTailInput<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn emit_range(self) -> Result<(), EmissionFailure> {
        cpp_try!(self.prepare()).emit_with_count_scope()
    }
}

impl<'p, 'a, 'u> ArrayTailWork<'p, 'a, 'u> {
    pub(super) fn emit_tail_body(&self) -> Result<(), EmissionFailure> {
        if self.zero_value_initialized() && PlainZeroStorage(self.source_element(), 0) {
            cpp_try!(self.lower().zero_bytes(self.address(), self.bytes(), 1));
            cpp_try!(self.zero_member_pointers());
            cpp_try!(self.record_zeroed());
        } else {
            cpp_try!(self.emit_with_repetition_scope());
        }
        Ok(())
    }

    pub(super) fn leaf_count(&self) -> u64 {
        LeafCount(self.tail())
    }

    pub(super) fn emit_loop(&self) -> Result<(), EmissionFailure> {
        let lower = self.lower();
        let i64 = IrType::scalar(IrKind::I64);
        let mut cursor: Place = crate::compat::zeroed::zeroed();
        cursor.storage = Value::slot(cpp_try!(
            lower.generated_slot(SlotKind::ConstructorArrayIndex, i64)
        ));
        let zero = cpp_try!(lower.integer(i64, 0));
        cpp_try!(lower.store(i64, &zero, &cursor));
        cpp_try!(lower.close_region());
        let condition = cpp_try!(lower.new_block(BlockKind::ConstructorArrayCond));
        let body = cpp_try!(lower.new_block(BlockKind::ConstructorArrayBody));
        let end = cpp_try!(lower.new_block(BlockKind::ConstructorArrayEnd));
        cpp_try!(lower.jump(condition));
        cpp_try!(lower.place(condition));
        let current = cpp_try!(lower.load(i64, &cursor));
        let bound = cpp_try!(lower.integer(i64, self.tail_bound()));
        let test = cpp_try!(lower.compare(ComparePredicate::Ult, i64, &current, &bound));
        cpp_try!(lower.branch(&test, body, end));
        cpp_try!(lower.place(body));
        let size = cpp_try!(self.loop_element_size());
        let factor = cpp_try!(lower.integer(i64, size));
        let offset = cpp_try!(lower.binary(BinaryOp::Mul, i64, &current, &factor, 0));
        cpp_try!(self.emit_omitted_item(&offset));
        cpp_try!(lower.close_region());
        let one = cpp_try!(lower.integer(i64, 1));
        let next = cpp_try!(lower.binary(BinaryOp::Add, i64, &current, &one, 0));
        cpp_try!(lower.store(i64, &next, &cursor));
        cpp_try!(lower.jump(condition));
        cpp_try!(lower.place(end));
        Ok(())
    }
}
