//! Translation of dev/src/sema/constant_class_storage.cpp.
#![forbid(unsafe_code)]

use crate::analyzer_h::AnalyzerFailure;
use crate::compat::node::Must as _;
use crate::compat::rewind_pool::{PoolKind, RewindPool};
use crate::compat::{BadAlloc, owned::Owned, vector};
use crate::constant_interpreter_cpp::{PrefixDemand, PrefixType, PrefixValue};
use crate::constant_interpreter_h::ConstantInterpreter;
use crate::constant_storage_h::{Allocation, ConstantStorage};
use crate::constant_values_h::ConstValueDraft;
use crate::pointer_map_h::PointerMap;
use crate::token_kind_h::TokenKind;

impl<'a> PrefixDemand<'_, '_, 'a> {
    #[inline(never)]
    pub(super) fn build(
        &mut self,
        ty: PrefixType<'a>,
        depth: u32,
        zero: bool,
    ) -> Result<PrefixValue<'a>, AnalyzerFailure> {
        if self.too_deep(depth) || self.at_limit() {
            self.stop();
            return Ok(PrefixValue::indeterminate());
        }
        if ty.is_array() {
            self.step();
            return Ok(ty.array(zero));
        }
        let Some(shape) = ty.class() else {
            self.step();
            if let Some(shape) = ty.parts() {
                if let Some(known) = crate::compat::cpp_try!(self.known_prefix(zero, shape)) {
                    return Ok(known);
                }
                let mut rows = crate::compat::cpp_try!(self.prefix_slots(shape.plan(), zero));
                let element = crate::compat::cpp_try!(self.build(
                    shape.element(),
                    depth.wrapping_add(1),
                    zero
                ));
                if self.at_limit() {
                    return Ok(PrefixValue::indeterminate());
                }
                rows.fill(element);
                return Ok(crate::compat::cpp_try!(self.publish_prefix(rows, 0, false)));
            }
            return if zero {
                self.zero_leaf(ty)
            } else {
                Ok(ty.scalar())
            };
        };
        if let Some(known) = crate::compat::cpp_try!(self.known_prefix(zero, shape)) {
            return Ok(known);
        }
        let plan = shape.plan();
        if self.exceeds_value_budget(plan.count()) {
            self.stop();
            return Ok(PrefixValue::indeterminate());
        }
        self.step();
        let mut rows = crate::compat::cpp_try!(self.prefix_slots(plan, zero));
        let class = shape.class_record().must();
        let mut zero_class = zero && !class.polymorphic.get();
        let mut index = 0u32;
        let mut base = class.bases.get();
        while let Some(link) = base {
            let ty = PrefixType::linked(&link.entity().r#type);
            let child = crate::compat::cpp_try!(self.build(ty, depth.wrapping_add(1), zero));
            rows.write(index, child);
            index = index.wrapping_add(1);
            zero_class = zero_class && ty.zero_child(child);
            base = link.next.get();
        }
        let is_union = class.key.get() == TokenKind::KW_UNION;
        let first = if zero && is_union {
            ConstantInterpreter::first_zero_member_record(class)
        } else {
            None
        };
        let extra = first.map_or(0, |first| first.ordinal.get().wrapping_add(1));
        let mut member = class.members.get();
        while let Some(link) = member {
            let ty = PrefixType::linked(&link.variable.get().must().r#type);
            let chosen = || first.is_some_and(|first| std::ptr::eq(first, link));
            let child = crate::compat::cpp_try!(self.build(
                ty,
                depth.wrapping_add(1),
                zero && (!is_union || chosen())
            ));
            rows.write(index.wrapping_add(link.ordinal.get()), child);
            if (!is_union || chosen())
                && !(link.bit_field.get() && link.variable.get().must().name.get().is_null())
            {
                zero_class = zero_class && ty.zero_child(child);
            }
            member = link.next.get();
        }
        if self.at_limit() {
            return Ok(PrefixValue::indeterminate());
        }
        Ok(crate::compat::cpp_try!(
            self.publish_prefix(rows, extra, zero_class)
        ))
    }
}

pub(super) fn record_mutable_allocation<'a>(
    arena: &mut RewindPool<ConstValueDraft<'a>>,
    allocations: &mut Vec<Allocation>,
    object: u32,
    generation: u32,
) -> Result<(), AnalyzerFailure> {
    if arena.bytes_reserved() == 0 {
        crate::compat::cpp_try!(arena.alloc_one(ConstValueDraft::zero()));
    }
    let allocation = Allocation {
        object,
        generation,
        mark: arena.mark(),
    };
    crate::compat::cpp_try!(vector::push(allocations, allocation));
    Ok(())
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn class_storage(&mut self) -> Result<&mut ConstantStorage<'a>, BadAlloc> {
        if self.storage_.is_null() {
            let storage = Owned::try_new_with(|| {
                Ok(ConstantStorage {
                    immutable_arena: RewindPool::new(PoolKind::Immutable),
                    mutable_arena: RewindPool::new(PoolKind::Mutable),
                    classes: [PointerMap::new(), PointerMap::new()],
                    values: Vec::new(),
                    complete: PointerMap::new(),
                    allocations: Vec::new(),
                    destructions: Vec::new(),
                    temporaries: Vec::new(),
                    has_dependent_temporaries: false,
                    heap: Vec::new(),
                    heap_values: 0,
                    live_allocations: 0,
                })
            })?;
            self.storage_.reset(Some(storage));
        }
        Ok(self.storage_.get_mut().must())
    }
}
