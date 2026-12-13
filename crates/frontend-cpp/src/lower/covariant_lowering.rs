//! Covariant result adjustment translation from dev/src/lower/covariant_lowering.cpp.
#![forbid(unsafe_code)]
use super::entity_records_h::ClassEntity;
use super::flat_map_h::FlatMapHash;
use super::function_records_h::FunctionEntity;
use super::program_lowering_cpp::BaseRouteFailure;
use super::program_lowering_h::*;
use super::semantic_types_h::{Type, TypeKind};
use super::vtable_records_h::VirtualBaseView;
use crate::compat::node::Must as _;

impl FlatMapHash<FunctionPair> for FunctionPairHash {
    fn hash(&self, key: &FunctionPair) -> u64 {
        (key.first as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.second as u64
    }
}

fn ResultClass(ty: &Type) -> Option<&ClassEntity> {
    let ty = ty.unqualified_type();
    if ty.kind != TypeKind::Class {
        return None;
    }
    ty.class_entity()
}

fn HasBase(derived: &ClassEntity, base: &ClassEntity) -> bool {
    if std::ptr::eq(derived, base) {
        return true;
    }
    for step in VirtualBaseView(derived) {
        if std::ptr::eq(step.base_record().class(), base) {
            return true;
        }
    }
    let mut edge = derived.bases.get();
    while let Some(step) = edge {
        if !step.is_virtual.get() && HasBase(step.class(), base) {
            return true;
        }
        edge = step.next.get();
    }
    false
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub(super) fn result_adjustment_for(
        &self,
        overrider: &'u FunctionEntity,
        introducer: &'u FunctionEntity,
        through: Option<&'u ClassEntity>,
        mut layout: impl FnMut(&'u ClassEntity) -> Result<u64, BaseRouteFailure>,
        mut route_for: impl FnMut(
            &'u ClassEntity,
            &'u ClassEntity,
        ) -> Result<BaseRoute<'u>, BaseRouteFailure>,
    ) -> Result<Option<ResultAdjustment<'u>>, BaseRouteFailure> {
        let mine = overrider.base.r#type.get().must().canonical_type();
        let theirs = introducer.base.r#type.get().must().canonical_type();
        // The identity comparison precedes either result type projection.
        if mine.element.ptr() == theirs.element.ptr() {
            return Ok(None);
        }
        let mine = mine.element_type().must();
        if !(mine.kind == TypeKind::Pointer || mine.is_reference()) {
            return Ok(None);
        }
        let from = ResultClass(mine.element_type().must());
        let theirs = theirs.element_type().must();
        let to = ResultClass(theirs.element_type().must());
        let (Some(from), Some(to)) = (from, to) else {
            return Ok(None);
        };
        if std::ptr::eq(from, to) {
            return Ok(None);
        }
        if let Some(through) = through
            && !std::ptr::eq(through, from)
            && !std::ptr::eq(through, to)
            && from.complete.get()
            && HasBase(from, through)
            && HasBase(through, to)
        {
            crate::compat::cpp_try!(layout(from));
            let first = crate::compat::cpp_try!(route_for(from, through));
            let second = crate::compat::cpp_try!(route_for(through, to));
            if second.via.is_none() {
                let offset = first.offset.wrapping_add(second.offset) as i64;
                if first.via.is_none() && offset == 0 {
                    return Ok(None);
                }
                return Ok(Some(ResultAdjustment {
                    from: Some(from),
                    via: first.via,
                    offset,
                    reference: mine.is_reference(),
                }));
            }
        }
        let key = FunctionPair {
            first: overrider,
            second: introducer,
        };
        if let Some(known) = self.result_adjustments_.find(&key) {
            return Ok(if known.needed {
                Some(known.adjustment)
            } else {
                None
            });
        }
        crate::compat::cpp_try!(layout(from));
        let route = crate::compat::cpp_try!(route_for(from, to));
        let found = KnownAdjustment {
            adjustment: ResultAdjustment {
                from: Some(from),
                via: route.via,
                offset: route.offset as i64,
                reference: mine.is_reference(),
            },
            needed: route.via.is_some() || route.offset != 0,
        };
        crate::compat::cpp_try!(self.result_adjustments_.insert(&key, &found));
        Ok(if found.needed {
            Some(found.adjustment)
        } else {
            None
        })
    }
}
