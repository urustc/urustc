//! Translation of dev/src/lower/itanium_layout.cpp: original Itanium table rows.
#![forbid(unsafe_code)]

use super::entity_records_h::{BaseClass, ClassEntity};
use super::flat_map_h::FlatMapHash;
use super::function_records_h::FunctionEntity;
use super::pointer_map_h::PointerMap;
use super::program_lowering_cpp::BaseRouteFailure;
use super::program_lowering_h::*;
use super::target_model_h::cxx_abi;
use super::vtable_records_h::{SlotKind, VirtualBaseCount, VirtualBaseView, VtableGroup};
use crate::compat::node::Must as _;
use std::ptr;

impl FlatMapHash<SignatureKey> for SignatureHash {
    fn hash(&self, key: &SignatureKey) -> u64 {
        (key.name as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.signature as u64
    }
}
impl FlatMapHash<VcallKey> for VcallHash {
    fn hash(&self, key: &VcallKey) -> u64 {
        (key.cls as u64).wrapping_mul(0x9E3779B97F4A7C15)
            ^ (key.name as u64).wrapping_mul(31)
            ^ key.signature as u64
    }
}
impl FlatMapHash<SegmentKey> for SegmentHash {
    fn hash(&self, key: &SegmentKey) -> u64 {
        (key.owner as u64).wrapping_mul(0x9E3779B97F4A7C15)
            ^ (key.cls as u64).wrapping_mul(31)
            ^ key.offset
    }
}

fn BaseClassOf(base: &BaseClass) -> &ClassEntity {
    base.base.get().must()
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn itanium_primary_base(
        &self,
        cls: &'u ClassEntity,
        is_virtual: &mut bool,
    ) -> Result<Option<&'u ClassEntity>, BaseRouteFailure> {
        Ok(crate::compat::cpp_try!(
            self.analyzer().itanium_primary(cls, is_virtual)
        ))
    }

    pub fn itanium_rows(&self, cls: &'u ClassEntity) -> Result<ItaniumRows, BaseRouteFailure> {
        let found = self.itanium_row_lists_.find(ptr::from_ref(cls).cast());
        if found != PointerMap::kMissing {
            return Ok(self.itanium_row_heads_.at(found as usize));
        }
        self.itanium_chain_.clear();
        let mut needs_full = false;
        let mut link = Some(cls);
        while let Some(current) = link {
            let known = self.itanium_row_lists_.find(ptr::from_ref(current).cast());
            if known != PointerMap::kMissing
                && (!needs_full
                    || self.itanium_row_heads_.at(known as usize).full != PointerMap::kMissing)
            {
                break;
            }
            crate::compat::cpp_try!(self.itanium_chain_.push((current, needs_full)));
            if known != PointerMap::kMissing || VirtualBaseCount(current) == 0 {
                break;
            }
            link = crate::compat::cpp_try!(self.itanium_primary_base(current, &mut needs_full));
        }
        for i in (0..self.itanium_chain_.len()).rev() {
            let step = self.itanium_chain_.at(i);
            crate::compat::cpp_try!(self.itanium_build_rows(step.0));
            if step.1 {
                crate::compat::cpp_try!(self.itanium_build_full(step.0));
            }
        }
        let idx = self.itanium_row_lists_.find(ptr::from_ref(cls).cast());
        Ok(self.itanium_row_heads_.at(idx as usize))
    }

    pub fn itanium_build_rows(&self, cls: &'u ClassEntity) -> Result<(), BaseRouteFailure> {
        if self.itanium_row_lists_.find(ptr::from_ref(cls).cast()) != PointerMap::kMissing {
            return Ok(());
        }
        let first = self.itanium_row_store_.len() as u32;
        if VirtualBaseCount(cls) != 0 {
            let mut primary_virtual = false;
            let primary =
                crate::compat::cpp_try!(self.itanium_primary_base(cls, &mut primary_virtual));
            if let Some(primary) = primary
                && (primary_virtual || VirtualBaseCount(primary) != 0)
            {
                let base = self
                    .itanium_row_heads_
                    .at(self.itanium_row_lists_.find(ptr::from_ref(primary).cast()) as usize);
                let from = if primary_virtual {
                    base.full
                } else {
                    base.first
                };
                let length = if primary_virtual {
                    base.count
                } else {
                    base.prefix
                };
                for j in 0..length {
                    let row = self.itanium_row_store_.at(from.wrapping_add(j) as usize);
                    if let Some(vbase) = row.vbase {
                        crate::compat::cpp_try!(self.itanium_vbase_positions_.insert(
                            &ClassPair {
                                cls,
                                base: ptr::from_ref(vbase).cast(),
                            },
                            &j,
                        ));
                    }
                    crate::compat::cpp_try!(self.itanium_row_store_.push(row));
                }
            }
            for vbase in VirtualBaseView(cls) {
                let shared = BaseClassOf(vbase.base_record());
                let key = ClassPair {
                    cls,
                    base: ptr::from_ref(shared).cast(),
                };
                if self.itanium_vbase_positions_.contains(&key) {
                    continue;
                }
                crate::compat::cpp_try!(self.itanium_vbase_positions_.insert(
                    &key,
                    &(self.itanium_row_store_.len() as u32).wrapping_sub(first),
                ));
                crate::compat::cpp_try!(self.itanium_row_store_.push(ItaniumRow {
                    vbase: Some(shared),
                    function: None,
                    holder: None,
                    level: None,
                    offset: 0,
                }));
            }
        }
        crate::compat::cpp_try!(self.itanium_row_lists_.set(
            ptr::from_ref(cls).cast(),
            self.itanium_row_heads_.len() as u32,
        ));
        crate::compat::cpp_try!(self.itanium_row_heads_.push(ItaniumRows {
            first,
            prefix: (self.itanium_row_store_.len() as u32).wrapping_sub(first),
            full: PointerMap::kMissing,
            count: 0,
        }));
        Ok(())
    }

    pub fn itanium_build_full(&self, cls: &'u ClassEntity) -> Result<(), BaseRouteFailure> {
        let index = self.itanium_row_lists_.find(ptr::from_ref(cls).cast());
        let rows = self.itanium_row_heads_.at(index as usize);
        if rows.full != PointerMap::kMissing {
            return Ok(());
        }
        let full = self.itanium_row_store_.len() as u32;
        crate::compat::cpp_try!(self.itanium_signatures_.clear_expected(64));
        for j in 0..rows.prefix {
            let row = self
                .itanium_row_store_
                .at(rows.first.wrapping_add(j) as usize);
            if let Some(function) = row.function {
                let key = if function.destructor.get() {
                    SignatureKey {
                        name: ptr::null(),
                        signature: ptr::null(),
                    }
                } else {
                    SignatureKey {
                        name: function.base.name.get().cast(),
                        signature: function.signature.ptr().cast(),
                    }
                };
                crate::compat::cpp_try!(self.itanium_signatures_.insert(&key, &1));
                crate::compat::cpp_try!(self.itanium_vcall_positions_.insert(
                    &VcallKey {
                        cls,
                        name: key.name,
                        signature: key.signature,
                    },
                    &j,
                ));
            }
            crate::compat::cpp_try!(self.itanium_row_store_.push(row));
        }
        self.itanium_row_base_.set(full);
        crate::compat::cpp_try!(self.itanium_vcall_walk(cls, cls, cls, 0));
        {
            let mut updated = self.itanium_row_heads_.at(index as usize);
            updated.full = full;
            self.itanium_row_heads_.set_at(index as usize, updated);
        }
        {
            let stored = (self.itanium_row_store_.len() as u32).wrapping_sub(full);
            let mut updated = self.itanium_row_heads_.at(index as usize);
            updated.count = stored;
            self.itanium_row_heads_.set_at(index as usize, updated);
        }
        Ok(())
    }

    pub fn itanium_full_rows(&self, cls: &'u ClassEntity) -> Result<ItaniumRows, BaseRouteFailure> {
        crate::compat::cpp_try!(self.itanium_rows(cls));
        crate::compat::cpp_try!(self.itanium_build_full(cls));
        let idx = self.itanium_row_lists_.find(ptr::from_ref(cls).cast());
        Ok(self.itanium_row_heads_.at(idx as usize))
    }

    pub fn itanium_vcall_walk(
        &self,
        owner: &'u ClassEntity,
        level: &'u ClassEntity,
        holder: &'u ClassEntity,
        offset: u64,
    ) -> Result<(), BaseRouteFailure> {
        let mut primary_virtual = false;
        let primary =
            crate::compat::cpp_try!(self.itanium_primary_base(holder, &mut primary_virtual));
        if let Some(primary) = primary
            && !primary_virtual
        {
            crate::compat::cpp_try!(self.itanium_vcall_walk(owner, level, primary, offset));
        }
        let slots = if let Some(virtuals) = holder.virtuals.get() {
            crate::compat::cpp_try!(self.analyzer().virtual_slots(holder));
            virtuals.vtable_slice()
        } else {
            &[]
        };
        for slot in slots {
            let function = slot.function.get().must();
            if function.base.owner.ptr() != holder.scope.ptr()
                || slot.kind == SlotKind::DeletingDestructor
            {
                continue;
            }
            let key = if function.destructor.get() {
                SignatureKey {
                    name: ptr::null(),
                    signature: ptr::null(),
                }
            } else {
                SignatureKey {
                    name: function.base.name.get().cast(),
                    signature: function.signature.ptr().cast(),
                }
            };
            if self.itanium_signatures_.contains(&key) {
                continue;
            }
            crate::compat::cpp_try!(self.itanium_signatures_.insert(&key, &1));
            crate::compat::cpp_try!(self.itanium_vcall_positions_.insert(
                &VcallKey {
                    cls: owner,
                    name: key.name,
                    signature: key.signature,
                },
                &(self.itanium_row_store_.len() as u32).wrapping_sub(self.itanium_row_base_.get()),
            ));
            crate::compat::cpp_try!(self.itanium_row_store_.push(ItaniumRow {
                vbase: None,
                function: Some(function),
                holder: Some(holder),
                level: Some(level),
                offset,
            }));
        }
        let mut edge = holder.bases.get();
        while let Some(base) = edge {
            let base_cls = BaseClassOf(base);
            if !base.is_virtual.get()
                && !primary.is_some_and(|p| ptr::eq(p, base_cls))
                && base_cls.dynamic.get()
            {
                crate::compat::cpp_try!(self.itanium_vcall_walk(
                    owner,
                    level,
                    base_cls,
                    offset.wrapping_add(base.offset.get()),
                ));
            }
            edge = base.next.get();
        }
        Ok(())
    }

    pub fn itanium_vbase_offset_offset(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<i64, BaseRouteFailure> {
        crate::compat::cpp_try!(self.itanium_rows(cls));
        let index = self.itanium_vbase_positions_.find(&ClassPair {
            cls,
            base: ptr::from_ref(base).cast(),
        });
        let Some(index) = index else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base the class does not have",
            ))
            .into());
        };
        Ok(-i64::from(cxx_abi(self.program_.target()).word_bytes) * (3 + i64::from(index)))
    }

    #[inline(never)]
    pub fn itanium_vcall_offset(
        &self,
        vbase: &'u ClassEntity,
        function: &'u FunctionEntity,
    ) -> Result<i64, BaseRouteFailure> {
        crate::compat::cpp_try!(self.itanium_full_rows(vbase));
        let key = if function.destructor.get() {
            VcallKey {
                cls: vbase,
                name: ptr::null(),
                signature: ptr::null(),
            }
        } else {
            VcallKey {
                cls: vbase,
                name: function.base.name.get().cast(),
                signature: function.signature.ptr().cast(),
            }
        };
        let index = self.itanium_vcall_positions_.find(&key);
        let Some(index) = index else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base without a vcall offset for a function its table overrides",
            ))
            .into());
        };
        Ok(-i64::from(cxx_abi(self.program_.target()).word_bytes) * (3 + i64::from(index)))
    }

    pub fn context_at(
        &self,
        context: &TableContext<'u>,
        segment: u32,
    ) -> Result<i64, BaseRouteFailure> {
        Ok(if context.construction {
            crate::compat::cpp_try!(self.construction_segment_offset(
                context.complete,
                context.cls,
                context.offset,
                segment,
            ))
        } else {
            let first = crate::compat::cpp_try!(self.segment_offsets(context.cls));
            self.segment_offsets_.at(first + segment as usize)
        } as i64)
    }

    pub fn itanium_table_rows(
        &self,
        group: &'u VtableGroup,
        segment: u32,
    ) -> Result<u32, BaseRouteFailure> {
        let segments = group.segments_slice();
        let own = &segments[segment as usize];
        let own_cls = own.cls.get().must();
        Ok(if segment != 0 && own.within == segment {
            crate::compat::cpp_try!(self.itanium_full_rows(own_cls)).count
        } else {
            crate::compat::cpp_try!(self.itanium_rows(own_cls)).prefix
        })
    }

    #[inline(never)]
    pub fn itanium_row_values(
        &self,
        context: &TableContext<'u>,
        segment: u32,
    ) -> Result<usize, BaseRouteFailure> {
        let class = context.cls;
        let group = class.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let holder = segments[segment as usize].cls.get().must();
        let count = crate::compat::cpp_try!(self.itanium_table_rows(group, segment));
        let rows = crate::compat::cpp_try!(self.itanium_rows(holder));
        let from = if segment != 0 && segments[segment as usize].within == segment {
            rows.full
        } else {
            rows.first
        };
        let own = crate::compat::cpp_try!(self.segment_offsets(context.cls));
        let table_at = crate::compat::cpp_try!(self.context_at(context, segment));
        self.itanium_row_values_.clear();
        for j in 0..count {
            let row = self.itanium_row_store_.at(from.wrapping_add(j) as usize);
            if let Some(vbase) = row.vbase {
                let value =
                    (crate::compat::cpp_try!(self.virtual_base_offset(context.complete, vbase))
                        as i64)
                        .wrapping_sub(table_at);
                crate::compat::cpp_try!(self.itanium_row_values_.push(value));
                continue;
            }
            let row_level = row.level.must();
            let level = if ptr::eq(row_level, holder) {
                segment
            } else {
                let offset =
                    crate::compat::cpp_try!(self.virtual_base_offset(context.cls, row_level));
                crate::compat::cpp_try!(self.group_segment(context.cls, offset, row_level))
            };
            let own_level = self.segment_offsets_.at(own + level as usize);
            let k = crate::compat::cpp_try!(self.group_segment(
                context.cls,
                own_level.wrapping_add(row.offset),
                row.holder.must(),
            ));
            let function = row.function.must();
            let slot = segments[k as usize]
                .first_entry
                .wrapping_add(function.vtable_slot());
            let entries = group.entries_slice();
            let slot = entries[slot as usize];
            let value = crate::compat::cpp_try!(self.context_at(context, slot.overrider))
                .wrapping_sub(table_at);
            crate::compat::cpp_try!(self.itanium_row_values_.push(value));
        }
        Ok(0)
    }

    #[inline(never)]
    pub fn group_segment(
        &self,
        owner: &'u ClassEntity,
        offset: u64,
        cls: &'u ClassEntity,
    ) -> Result<u32, BaseRouteFailure> {
        let sentinel = SegmentKey {
            owner,
            offset: 0,
            cls: ptr::null(),
        };
        if !self.group_segments_.contains(&sentinel) {
            crate::compat::cpp_try!(self.group_segments_.insert(&sentinel, &0));
            let group = owner.virtuals.get().must().group.get().must();
            let segments = group.segments_slice();
            let offsets = crate::compat::cpp_try!(self.segment_offsets(owner));
            for i in 1..(segments.len() as u32) {
                let key = SegmentKey {
                    owner,
                    offset: self.segment_offsets_.at(offsets + i as usize),
                    cls: segments[i as usize].cls.ptr(),
                };
                if !self.group_segments_.contains(&key) {
                    crate::compat::cpp_try!(self.group_segments_.insert(&key, &i));
                }
            }
        }
        let found = self
            .group_segments_
            .find(&SegmentKey { owner, offset, cls });
        let Some(found) = found else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base's subobject without a table segment",
            ))
            .into());
        };
        Ok(found)
    }
}
