//! Translation of dev/src/lower/virtual_base_lowering.cpp.
//! Table producers and function-level virtual-base/VTT consumers.
#![forbid(unsafe_code)]

use super::abi_encoder_h::AbiTarget;
use super::abi_mangle_h::*;
use super::entity_records_h::{BaseClass, ClassEntity, Entity};
use super::flat_map_h::FlatMapHash;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{BaseAccess, FunctionLowering, Place, RValue};
use super::ir_symbol_model_h::*;
use super::lowir_instruction_h::{SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{SymbolKind, SymbolMetadata};
use super::lowir_types_h::{ComparePredicate, Type, TypeKind, ValueKind};
use super::member_pointer_representation_cpp::{AbiTableHeaderBytes, AbiWordType};
use super::pointer_map_h::PointerMap;
use super::program_lowering_cpp::BaseRouteFailure;
use super::program_lowering_h::*;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::cxx_abi;
use super::vtable_lowering_cpp::{AddressItem, EntryItem, ScalarItem};
use super::vtable_records_h::{VirtualBaseCount, VirtualBaseView, VtableGroup, VtableSegment};
use crate::compat::{BadAlloc, byte_string::ByteString, decimal, node::Must as _, vector};
use std::ptr;

impl FlatMapHash<PlaceKey> for PlaceHash {
    fn hash(&self, key: &PlaceKey) -> u64 {
        (key.rows as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.base as u64
    }
}
impl FlatMapHash<ClassPair> for ClassPairHash {
    fn hash(&self, key: &ClassPair) -> u64 {
        (key.cls as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.base as u64
    }
}
impl FlatMapHash<SubobjectKey> for SubobjectHash {
    fn hash(&self, key: &SubobjectKey) -> u64 {
        (key.cls as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.offset
    }
}
impl FlatMapHash<ConstructionKey> for ConstructionHash {
    fn hash(&self, key: &ConstructionKey) -> u64 {
        (key.complete as u64).wrapping_mul(0x9E3779B97F4A7C15) ^ key.cls as u64 ^ (key.offset << 20)
    }
}

fn BaseClassOf(base: &BaseClass) -> &ClassEntity {
    base.base.get().must()
}

fn VttSegment(segment: &VtableSegment, i: u32) -> bool {
    (!segment.shared || segment.within == i)
        && (VirtualBaseCount(segment.cls.get().must()) != 0 || segment.within != 0)
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    pub fn vbase_rows(&self, cls: &'u ClassEntity) -> Result<u32, BadAlloc> {
        let found = self.vbase_rows_.find(ptr::from_ref(cls).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let primary = cls
            .virtuals
            .get()
            .and_then(|virtuals| virtuals.primary_base.get());
        let inherited = primary
            .map(BaseClassOf)
            .filter(|primary_cls| VirtualBaseCount(primary_cls) != 0);
        let inherited_first = if let Some(inherited) = inherited {
            crate::compat::cpp_try!(self.vbase_rows(inherited))
        } else {
            0
        };
        let inherited_count = inherited.map_or(0, VirtualBaseCount);
        let vbases = VirtualBaseView(cls);
        let count = vbases.len() as u32;
        let mut same = inherited_count == count;
        if let Some(inherited) = inherited {
            let inherited_vbases = VirtualBaseView(inherited);
            let mut i = 0;
            while same && i < count {
                same = vbases[i as usize].base_record().base.ptr()
                    == inherited_vbases[i as usize].base_record().base.ptr();
                i += 1;
            }
        }
        if same {
            crate::compat::cpp_try!(
                self.vbase_rows_
                    .set(ptr::from_ref(cls).cast(), inherited_first)
            );
            return Ok(inherited_first);
        }
        let first = self.vbase_row_store_.len() as u32;
        crate::compat::cpp_try!(
            self.vbase_row_store_
                .resize(first.wrapping_add(count) as usize, None)
        );
        for k in 0..inherited_count {
            let stored = self
                .vbase_row_store_
                .at(inherited_first.wrapping_add(k) as usize);
            let at_index = first.wrapping_add(k) as usize;
            self.vbase_row_store_.set_at(at_index, stored);
        }
        let mut next = inherited_count;
        for i in 0..count {
            let base = BaseClassOf(vbases[i as usize].base_record());
            let listed = if inherited.is_some() {
                self.virtual_base_places_.find(&PlaceKey {
                    rows: inherited_first,
                    base: ptr::from_ref(base).cast(),
                })
            } else {
                None
            };
            let row = if let Some(listed) = listed {
                listed.row
            } else {
                let row = next;
                next = next.wrapping_add(1);
                row
            };
            self.vbase_row_store_
                .set_at(first.wrapping_add(row) as usize, Some(base));
            crate::compat::cpp_try!(self.virtual_base_places_.insert(
                &PlaceKey {
                    rows: first,
                    base: ptr::from_ref(base).cast(),
                },
                &VirtualBasePlace {
                    position: i,
                    row,
                    vtt: PointerMap::kMissing,
                },
            ));
        }
        crate::compat::cpp_try!(self.vbase_rows_.set(ptr::from_ref(cls).cast(), first));
        Ok(first)
    }

    pub fn virtual_base_place(
        &self,
        cls: &'u ClassEntity,
        base: &'u Entity,
    ) -> Result<VirtualBasePlace, BadAlloc> {
        let place = if VirtualBaseCount(cls) != 0 {
            let rows = crate::compat::cpp_try!(self.vbase_rows(cls));
            self.virtual_base_places_.find(&PlaceKey { rows, base })
        } else {
            None
        };
        Ok(if let Some(place) = place {
            place
        } else {
            VirtualBasePlace {
                position: PointerMap::kMissing,
                row: PointerMap::kMissing,
                vtt: PointerMap::kMissing,
            }
        })
    }

    pub fn virtual_base_position(
        &self,
        cls: &'u ClassEntity,
        base: &'u Entity,
    ) -> Result<u32, BadAlloc> {
        Ok(crate::compat::cpp_try!(self.virtual_base_place(cls, base)).position)
    }

    pub fn virtual_base_offset(
        &self,
        complete: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<u64, BaseRouteFailure> {
        crate::compat::cpp_try!(self.size_of(complete.base.r#type.get().must(), 0));
        let position = crate::compat::cpp_try!(self.virtual_base_position(complete, &base.base));
        if position == PointerMap::kMissing {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base the class does not have",
            ))
            .into());
        }
        Ok(VirtualBaseView(complete)[position as usize]
            .base_record()
            .offset
            .get())
    }

    #[inline(never)]
    pub fn base_route(
        &self,
        derived: &'u ClassEntity,
        base: &'u ClassEntity,
        location: u32,
    ) -> Result<BaseRoute<'u>, BaseRouteFailure> {
        let mut route = BaseRoute {
            via: None,
            offset: 0,
        };
        if VirtualBaseCount(derived) == 0 {
            if crate::compat::cpp_try!(self.base_path_offset(
                derived,
                base,
                &mut route.offset,
                location,
            )) {
                return Ok(route);
            }
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a conversion to a class that is not a base",
            ))
            .into());
        }
        let key = ClassPair {
            cls: derived,
            base: ptr::from_ref(base).cast(),
        };
        let known = self.base_routes_.find(&key);
        if let Some(known) = known {
            return Ok(known);
        }
        if !crate::compat::cpp_try!(self.base_path_offset(
            derived,
            base,
            &mut route.offset,
            location,
        )) {
            let position = crate::compat::cpp_try!(self.virtual_base_position(derived, &base.base));
            let holder = crate::compat::cpp_try!(self.virtual_holder(derived, base));
            if holder != PointerMap::kMissing && holder < position {
                let via = BaseClassOf(VirtualBaseView(derived)[holder as usize].base_record());
                route.via = Some(via);
                if !crate::compat::cpp_try!(self.base_path_offset(
                    via,
                    base,
                    &mut route.offset,
                    location,
                )) {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a base its virtual base's subobject does not hold",
                    ))
                    .into());
                }
            } else if position != PointerMap::kMissing {
                route = BaseRoute {
                    via: Some(BaseClassOf(
                        VirtualBaseView(derived)[position as usize].base_record(),
                    )),
                    offset: 0,
                };
            } else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a conversion to a class that is not a base",
                ))
                .into());
            }
        }
        crate::compat::cpp_try!(self.base_routes_.insert(&key, &route));
        Ok(route)
    }

    pub(super) fn virtual_holder(
        &self,
        derived: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<u32, BadAlloc> {
        let rows = crate::compat::cpp_try!(self.vbase_rows(derived));
        let sentinel = PlaceKey {
            rows,
            base: ptr::null(),
        };
        if !self.virtual_holders_.contains(&sentinel) {
            crate::compat::cpp_try!(
                self.virtual_holders_
                    .insert(&sentinel, &PointerMap::kMissing)
            );
            for (i, vbase) in VirtualBaseView(derived).iter().enumerate() {
                let i = i as u32;
                let shared = BaseClassOf(vbase.base_record());
                if self.virtual_holders_.contains(&PlaceKey {
                    rows,
                    base: ptr::from_ref(shared).cast(),
                }) {
                    continue;
                }
                crate::compat::cpp_try!(self.holder_walk_.assign(1, shared));
                while let Some(cls) = self.holder_walk_.pop() {
                    let mut step = cls.bases.get();
                    while let Some(current) = step {
                        let next = BaseClassOf(current);
                        let key = PlaceKey {
                            rows,
                            base: ptr::from_ref(next).cast(),
                        };
                        if !current.is_virtual.get() && !self.virtual_holders_.contains(&key) {
                            crate::compat::cpp_try!(self.virtual_holders_.insert(&key, &i));
                            crate::compat::cpp_try!(self.holder_walk_.push(next));
                        }
                        step = current.next.get();
                    }
                }
            }
        }
        let holder = self.virtual_holders_.find(&PlaceKey {
            rows,
            base: ptr::from_ref(base).cast(),
        });
        Ok(if let Some(holder) = holder {
            holder
        } else {
            PointerMap::kMissing
        })
    }

    #[inline(never)]
    pub fn virtual_base_order(&self, cls: &'u ClassEntity) -> Result<usize, BadAlloc> {
        let found = self.virtual_orders_.find(ptr::from_ref(cls).cast());
        if found != PointerMap::kMissing {
            return Ok(found as usize);
        }
        crate::compat::cpp_try!(self.order_stack_.assign(1, cls));
        while let Some(top_class) = self.order_stack_.last() {
            let waiting = self.order_stack_.len();
            let mut bases = top_class.bases.get();
            while let Some(base) = bases {
                let next = BaseClassOf(base);
                if VirtualBaseCount(next) != 0
                    && self.virtual_orders_.find(ptr::from_ref(next).cast()) == PointerMap::kMissing
                {
                    crate::compat::cpp_try!(self.order_stack_.push(next));
                }
                bases = base.next.get();
            }
            if self.order_stack_.len() != waiting {
                continue;
            }
            self.order_stack_.pop();
            if self.virtual_orders_.find(ptr::from_ref(top_class).cast()) != PointerMap::kMissing {
                continue;
            }
            self.order_positions_.clear();
            let vbases = VirtualBaseView(top_class);
            let count = vbases.len() as u32;
            for i in 0..count {
                crate::compat::cpp_try!(
                    self.order_positions_
                        .set(vbases[i as usize].base_record().base.ptr().cast(), i)
                );
            }
            crate::compat::cpp_try!(self.order_listed_.assign(count as usize, 0));
            let first = self.virtual_order_store_.len() as u32;
            let place = |shared: &'u ClassEntity| -> Result<(), BadAlloc> {
                let at = self.order_positions_.find(ptr::from_ref(shared).cast());
                if self.order_listed_.at(at as usize) != 0 {
                    return Ok(());
                }
                self.order_listed_.set_at(at as usize, 1);
                self.virtual_order_store_
                    .push(vbases[at as usize].base_record())
            };
            let mut bases = top_class.bases.get();
            while let Some(base) = bases {
                let next = BaseClassOf(base);
                let inherited = if VirtualBaseCount(next) != 0 {
                    self.virtual_orders_.find(ptr::from_ref(next).cast())
                } else {
                    0
                };
                for i in 0..VirtualBaseCount(next) {
                    let stored = self
                        .virtual_order_store_
                        .at(inherited.wrapping_add(i) as usize);
                    crate::compat::cpp_try!(place(BaseClassOf(stored)));
                }
                if base.is_virtual.get() {
                    crate::compat::cpp_try!(place(next));
                }
                bases = base.next.get();
            }
            crate::compat::cpp_try!(
                self.virtual_orders_
                    .set(ptr::from_ref(top_class).cast(), first)
            );
        }
        Ok(self.virtual_orders_.find(ptr::from_ref(cls).cast()) as usize)
    }

    pub fn vbase_row_offset(
        &self,
        cls: &'u ClassEntity,
        base: Option<&'u ClassEntity>,
    ) -> Result<i64, BaseRouteFailure> {
        let Some(base) = base else {
            crate::compat::cpp_try!(self.itanium_rows(cls));
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base the class does not have",
            ))
            .into());
        };
        self.itanium_vbase_offset_offset(cls, base)
    }

    pub fn vtt_size(&self, cls: &'u ClassEntity) -> Result<u32, BadAlloc> {
        let found = self.vtt_sizes_.find(ptr::from_ref(cls).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let mut size = 1u32;
        let mut base = cls.bases.get();
        while let Some(current) = base {
            if !current.is_virtual.get() && VirtualBaseCount(BaseClassOf(current)) != 0 {
                size =
                    size.wrapping_add(crate::compat::cpp_try!(self.vtt_size(BaseClassOf(current))));
            }
            base = current.next.get();
        }
        let group = cls.virtuals.get().and_then(|virtuals| virtuals.group.get());
        if let Some(group) = group {
            let segments = group.segments_slice();
            for i in 1..(segments.len() as u32) {
                size = size.wrapping_add(u32::from(VttSegment(&segments[i as usize], i)));
            }
        }
        crate::compat::cpp_try!(self.vtt_sizes_.set(ptr::from_ref(cls).cast(), size));
        Ok(size)
    }

    pub fn vtt_positions(&self, cls: &'u ClassEntity) -> Result<u32, BaseRouteFailure> {
        let found = self.vtt_segments_.find(ptr::from_ref(cls).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let mut index = 1u32;
        let mut base = cls.bases.get();
        while let Some(current) = base {
            crate::compat::cpp_try!(
                self.vtt_base_positions_
                    .set(ptr::from_ref(current).cast(), index)
            );
            if !current.is_virtual.get() && VirtualBaseCount(BaseClassOf(current)) != 0 {
                index = index
                    .wrapping_add(crate::compat::cpp_try!(self.vtt_size(BaseClassOf(current))));
            }
            base = current.next.get();
        }
        let first = self.vtt_segment_store_.len() as u32;
        crate::compat::cpp_try!(self.vtt_segment_store_.push(index));
        let group = cls.virtuals.get().and_then(|virtuals| virtuals.group.get());
        if let Some(group) = group {
            crate::compat::cpp_try!(self.vtt_segment_store_.resize(
                first.wrapping_add(group.segments_slice().len() as u32) as usize,
                index,
            ));
            let order = crate::compat::cpp_try!(self.vtt_pointer_order(cls));
            for k in 0..self.vtt_order_store_.at(order as usize) {
                let at = first.wrapping_add(
                    self.vtt_order_store_
                        .at(order.wrapping_add(1).wrapping_add(k) as usize),
                );
                self.vtt_segment_store_.set_at(at as usize, index);
                index = index.wrapping_add(1);
            }
        }
        crate::compat::cpp_try!(self.vtt_segments_.set(ptr::from_ref(cls).cast(), first));
        Ok(first)
    }

    #[inline(never)]
    pub fn vtt_pointer_order(&self, cls: &'u ClassEntity) -> Result<u32, BaseRouteFailure> {
        let found = self.vtt_orders_.find(ptr::from_ref(cls).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        let group = cls.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let offsets = crate::compat::cpp_try!(self.segment_offsets(cls));
        crate::compat::cpp_try!(self.vtt_subobjects_.clear_expected(segments.len()));
        let mut expected = 0u32;
        for i in 1..(segments.len() as u32) {
            crate::compat::cpp_try!(self.vtt_subobjects_.insert(
                &SubobjectKey {
                    offset: self.segment_offsets_.at(offsets + i as usize),
                    cls: segments[i as usize].cls.ptr(),
                },
                &i,
            ));
            expected = expected.wrapping_add(u32::from(VttSegment(&segments[i as usize], i)));
        }
        let first = self.vtt_order_store_.len() as u32;
        crate::compat::cpp_try!(self.vtt_order_store_.push(0));
        self.vtt_walked_.clear();
        crate::compat::cpp_try!(self.vtt_pointer_walk(cls, cls, 0, false));
        {
            let stored = (self.vtt_order_store_.len() - first as usize - 1) as u32;
            self.vtt_order_store_.set_at(first as usize, stored);
        }
        if self.vtt_order_store_.at(first as usize) != expected {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a VTT whose virtual pointers the inheritance graph does not list",
            ))
            .into());
        }
        crate::compat::cpp_try!(self.vtt_orders_.set(ptr::from_ref(cls).cast(), first));
        Ok(first)
    }

    pub fn vtt_pointer_walk(
        &self,
        complete: &'u ClassEntity,
        cls: &'u ClassEntity,
        offset: u64,
        morally_virtual: bool,
    ) -> Result<(), BaseRouteFailure> {
        if VirtualBaseCount(cls) == 0 && !morally_virtual {
            return Ok(());
        }
        let primary = cls
            .virtuals
            .get()
            .and_then(|virtuals| virtuals.primary_base.get());
        let mut base = cls.bases.get();
        while let Some(current) = base {
            let next = BaseClassOf(current);
            if next.dynamic.get() {
                let mut moral = morally_virtual;
                let mut at = offset.wrapping_add(current.offset.get());
                let mut visit = true;
                if current.is_virtual.get() {
                    if self.vtt_walked_.find(ptr::from_ref(next).cast()) != PointerMap::kMissing {
                        visit = false;
                    } else {
                        crate::compat::cpp_try!(
                            self.vtt_walked_.set(ptr::from_ref(next).cast(), 1)
                        );
                        at = crate::compat::cpp_try!(self.virtual_base_offset(complete, next));
                        moral = true;
                    }
                }
                if visit {
                    if (!primary.is_some_and(|p| ptr::eq(p, current)) || current.is_virtual.get())
                        && (VirtualBaseCount(next) != 0 || moral)
                    {
                        let found = self.vtt_subobjects_.find(&SubobjectKey {
                            offset: at,
                            cls: next,
                        });
                        let Some(segment) = found.filter(|&segment| {
                            VttSegment(
                                &complete
                                    .virtuals
                                    .get()
                                    .must()
                                    .group
                                    .get()
                                    .must()
                                    .segments_slice()[segment as usize],
                                segment,
                            )
                        }) else {
                            return Err(crate::compat::cpp_try!(LoweringError::new(
                                0,
                                c"a VTT's virtual pointer for a subobject without a table segment",
                            ))
                            .into());
                        };
                        crate::compat::cpp_try!(self.vtt_order_store_.push(segment));
                    }
                    crate::compat::cpp_try!(self.vtt_pointer_walk(complete, next, at, moral));
                }
            }
            base = current.next.get();
        }
        Ok(())
    }

    pub fn vtt_base_index(
        &self,
        cls: &'u ClassEntity,
        direct: Option<&'u BaseClass>,
    ) -> Result<u32, BaseRouteFailure> {
        let first = crate::compat::cpp_try!(self.vtt_positions(cls));
        Ok(if let Some(direct) = direct {
            self.vtt_base_positions_.find(ptr::from_ref(direct).cast())
        } else {
            self.vtt_segment_store_.at(first as usize)
        })
    }

    pub fn vtt_segment_index(
        &self,
        cls: &'u ClassEntity,
        segment: u32,
    ) -> Result<u32, BaseRouteFailure> {
        let first = crate::compat::cpp_try!(self.vtt_positions(cls));
        Ok(self
            .vtt_segment_store_
            .at(first.wrapping_add(segment) as usize))
    }

    #[inline(never)]
    pub fn vtt_virtual_index(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<u32, BaseRouteFailure> {
        let place = crate::compat::cpp_try!(self.virtual_base_place(cls, &base.base));
        if place.position == PointerMap::kMissing {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                0,
                c"a virtual base the class does not have",
            ))
            .into());
        }
        if place.vtt != PointerMap::kMissing {
            return Ok(crate::compat::cpp_try!(self.vtt_size(cls)).wrapping_add(place.vtt));
        }
        let rows = crate::compat::cpp_try!(self.vbase_rows(cls));
        let mut index = 0u32;
        for vbase in VirtualBaseView(cls) {
            let shared = BaseClassOf(vbase.base_record());
            let key = PlaceKey {
                rows,
                base: ptr::from_ref(shared).cast(),
            };
            let mut entry = self.virtual_base_places_.find(&key).must();
            entry.vtt = index;
            crate::compat::cpp_try!(self.virtual_base_places_.set(&key, &entry));
            if VirtualBaseCount(shared) != 0 {
                index = index.wrapping_add(crate::compat::cpp_try!(self.vtt_size(shared)));
            }
        }
        let size = crate::compat::cpp_try!(self.vtt_size(cls));
        Ok(size.wrapping_add(
            self.virtual_base_places_
                .find(&PlaceKey {
                    rows,
                    base: ptr::from_ref(base).cast(),
                })
                .must()
                .vtt,
        ))
    }

    pub fn construction_segment_offset(
        &self,
        complete: &'u ClassEntity,
        cls: &'u ClassEntity,
        offset: u64,
        segment: u32,
    ) -> Result<u64, BaseRouteFailure> {
        let group = cls.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let offsets = crate::compat::cpp_try!(self.segment_offsets(cls));
        let within = segments[segment as usize].within;
        if within == 0 {
            return Ok(offset.wrapping_add(self.segment_offsets_.at(offsets + segment as usize)));
        }
        Ok(crate::compat::cpp_try!(
            self.virtual_base_offset(complete, segments[within as usize].cls.get().must())
        )
        .wrapping_add(self.segment_offsets_.at(offsets + segment as usize))
        .wrapping_sub(self.segment_offsets_.at(offsets + within as usize)))
    }

    #[inline(never)]
    pub fn construction_owner(
        &self,
        complete: &'u ClassEntity,
        cls: &'u ClassEntity,
        offset: u64,
        segment: u32,
    ) -> Result<u32, BaseRouteFailure> {
        let identity = ConstructionKey {
            complete,
            cls,
            offset,
        };
        let known = self.context_owners_.find(&identity);
        if let Some(known) = known {
            return Ok(self
                .context_owner_store_
                .at(known.wrapping_add(segment) as usize));
        }
        let group = cls.virtuals.get().must().group.get().must();
        let segments = group.segments_slice();
        let count = segments.len() as u32;
        let first = self.context_owner_store_.len() as u32;
        crate::compat::cpp_try!(self.context_owners_.insert(&identity, &first));
        let mut at = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut at, count as usize, 0u64));
        for k in 0..count {
            at[k as usize] =
                crate::compat::cpp_try!(self.construction_segment_offset(complete, cls, offset, k));
        }
        self.owner_heads_.clear();
        let mut next = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut next,
            count as usize,
            PointerMap::kMissing,
        ));
        for k in (1..count).rev() {
            let segment = &segments[k as usize];
            let class = segment.cls.get().must();
            let Some(primary) = class.virtuals.get().must().primary_base.get() else {
                continue;
            };
            if !primary.is_virtual.get() {
                continue;
            }
            next[k as usize] = self.owner_heads_.find(primary.base.ptr().cast());
            crate::compat::cpp_try!(self.owner_heads_.set(primary.base.ptr().cast(), k));
        }
        self.owner_chain_.clear();
        let mut link = Some(cls);
        while let Some(class) = link {
            let primary = class.virtuals.get().must().primary_base.get();
            if let Some(primary) = primary
                && primary.is_virtual.get()
            {
                crate::compat::cpp_try!(self.owner_chain_.set(primary.base.ptr().cast(), 1));
            }
            link = if let Some(primary) = primary
                && !primary.is_virtual.get()
            {
                Some(BaseClassOf(primary))
            } else {
                None
            };
        }
        let mut parent = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut parent,
            count as usize,
            PointerMap::kMissing,
        ));
        for s in 1..count {
            let part = segments[s as usize];
            if part.within != s {
                if part.shared {
                    parent[s as usize] = part.parent;
                }
                continue;
            }
            let mut k = self.owner_heads_.find(part.cls.ptr().cast());
            while k != PointerMap::kMissing && parent[s as usize] == PointerMap::kMissing {
                if k != s && at[k as usize] == at[s as usize] {
                    parent[s as usize] = k;
                }
                k = next[k as usize];
            }
            if parent[s as usize] == PointerMap::kMissing
                && at[s as usize] == at[0]
                && self.owner_chain_.find(part.cls.ptr().cast()) != PointerMap::kMissing
            {
                parent[s as usize] = 0;
            }
        }
        crate::compat::cpp_try!(
            self.context_owner_store_
                .resize(first.wrapping_add(count) as usize, PointerMap::kMissing)
        );
        for s in 0..count {
            let mut root = s;
            let mut steps = 0;
            while parent[root as usize] != PointerMap::kMissing && steps < count {
                root = parent[root as usize];
                steps += 1;
            }
            self.context_owner_store_
                .set_at(first.wrapping_add(s) as usize, root);
        }
        Ok(self
            .context_owner_store_
            .at(first.wrapping_add(segment) as usize))
    }

    pub fn row_count(
        &self,
        group: Option<&'u VtableGroup>,
        segment: u32,
    ) -> Result<u32, BaseRouteFailure> {
        if let Some(group) = group {
            self.itanium_table_rows(group, segment)
        } else {
            Ok(0)
        }
    }

    #[inline(never)]
    pub fn vtt_symbol(&self, entity: &'u ClassEntity) -> Result<SymbolId, SymbolFailure> {
        let found = self.vtts_.find(ptr::from_ref(entity).cast());
        if found != PointerMap::kMissing {
            return Ok(found);
        }
        crate::compat::cpp_try!(self.vtable_symbol(entity));
        let object = crate::compat::cpp_try!(self.class_object(entity, ABI_TARGET_VTT));
        let internal =
            crate::compat::cpp_try!(self.entity_locality(&entity.base)) != Locality::External;
        let mut spelling = crate::compat::cpp_try!(self.class_spelling(entity));
        crate::compat::cpp_try!(spelling.append(b"____vtt"));
        let symbol = if internal {
            let s = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(s as usize, stored);
            }
            s
        } else {
            crate::compat::cpp_try!(self.external_symbol(object.as_bytes(), spelling.as_bytes()))
        };
        crate::compat::cpp_try!(self.vtts_.set(ptr::from_ref(entity).cast(), symbol));
        if self.program_.symbol(symbol as usize).kind != SymbolKind::Unresolved {
            return Ok(symbol);
        }
        if !ProgramLowering::emits_vtable(entity) {
            let mut pending = PendingDeclaration {
                symbol: 0,
                function: false,
                variant: EntryVariant::Complete,
                signature: 0,
                typed: false,
                r#type: Type::scalar(TypeKind::Void),
                metadata: SymbolMetadata::default(),
                defined_here: false,
            };
            pending.symbol = symbol;
            pending.function = false;
            pending.typed = false;
            pending.metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_STRONG };
            if !internal {
                pending.metadata.facts.visibility = self.class_visibility(entity, false);
            }
            if self.symbol_objects_.at(symbol as usize) != 0 {
                pending.metadata.object = self.symbol_objects_.at(symbol as usize);
            }
            crate::compat::cpp_try!(self.set_pending(symbol, &pending, None));
            return Ok(symbol);
        }
        let mut entries = Vec::new();
        crate::compat::cpp_try!(self.vtt_entries(entity, entity, 0, true, &mut entries));
        let first = self.program_.data_items_len() as u32;
        for entry in &entries {
            crate::compat::cpp_try!(self.data_item(&AddressItem(
                &self.program_,
                entry.symbol,
                entry.addend,
            )));
        }
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = if internal { SBM_INTERNAL } else { SBM_WEAK };
        if !internal {
            metadata.facts.visibility = self.class_visibility(entity, true);
        }
        metadata.facts.flags |= super::lowir_types_h::SF_OBJECT_ROOT.0;
        crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
        Ok(symbol)
    }

    pub fn vtt_entries(
        &self,
        complete: &'u ClassEntity,
        cls: &'u ClassEntity,
        offset: u64,
        top: bool,
        out: &mut Vec<TableAddress>,
    ) -> Result<(), SymbolFailure> {
        let address = if top {
            crate::compat::cpp_try!(self.table_address(complete, 0))
        } else {
            crate::compat::cpp_try!(self.construction_address(complete, cls, offset, 0))
        };
        crate::compat::cpp_try!(vector::push(out, address));
        let mut base = cls.bases.get();
        while let Some(current) = base {
            if !current.is_virtual.get() && VirtualBaseCount(BaseClassOf(current)) != 0 {
                crate::compat::cpp_try!(self.vtt_entries(
                    complete,
                    BaseClassOf(current),
                    offset.wrapping_add(current.offset.get()),
                    false,
                    out,
                ));
            }
            base = current.next.get();
        }
        if cls.virtuals.get().must().group.get().is_some() {
            let order = crate::compat::cpp_try!(self.vtt_pointer_order(cls));
            let mut k = 0;
            while k < self.vtt_order_store_.at(order as usize) {
                let i = self
                    .vtt_order_store_
                    .at(order.wrapping_add(1).wrapping_add(k) as usize);
                let address = if top {
                    crate::compat::cpp_try!(self.table_address(complete, i))
                } else {
                    crate::compat::cpp_try!(self.construction_address(complete, cls, offset, i))
                };
                crate::compat::cpp_try!(vector::push(out, address));
                k = k.wrapping_add(1);
            }
        }
        if top {
            for vbase in VirtualBaseView(complete) {
                let base = vbase.base_record();
                let class = BaseClassOf(base);
                if VirtualBaseCount(class) != 0 {
                    let base_offset = base.offset.get();
                    crate::compat::cpp_try!(self.vtt_entries(
                        complete,
                        class,
                        base_offset,
                        false,
                        out,
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn construction_address(
        &self,
        complete: &'u ClassEntity,
        cls: &'u ClassEntity,
        offset: u64,
        mut segment: u32,
    ) -> Result<TableAddress, SymbolFailure> {
        let group = cls.virtuals.get().must().group.get().must();
        segment = crate::compat::cpp_try!(self.construction_owner(complete, cls, offset, segment));
        let identity = ConstructionKey {
            complete,
            cls,
            offset,
        };
        let known = self.construction_tables_.find(&identity);
        if let Some(known) = known {
            let at = known.wrapping_add(segment) as usize;
            return Ok(TableAddress {
                symbol: self.construction_symbols_.at(at),
                addend: self.construction_points_.at(at),
            });
        }
        let segments = group.segments_slice();
        let entries = group.entries_slice();
        let segment_count = segments.len() as u32;
        let slots = self.construction_symbols_.len() as u32;

        crate::compat::cpp_try!(
            self.construction_symbols_
                .resize(slots.wrapping_add(segment_count) as usize, kNoId)
        );
        crate::compat::cpp_try!(
            self.construction_points_
                .resize(slots.wrapping_add(segment_count) as usize, 0)
        );
        crate::compat::cpp_try!(self.construction_tables_.insert(&identity, &slots));
        let mut target = AbiTarget {
            kind: ABI_TARGET_CONSTRUCTION_VTABLE,
            ..Default::default()
        };
        target.node = crate::compat::cpp_try!(self.abi_type(complete.base.r#type.get().must()));
        target.base = crate::compat::cpp_try!(self.abi_type(cls.base.r#type.get().must()));
        target.offset = offset as i64;
        let mut object = ByteString::new();
        crate::compat::cpp_try!(
            self.abi_graph_
                .encode_with(&self.encoder_, &target, &mut object)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.counters_
                .mangled_names
                .set(self.counters_.mangled_names.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.counters_.mangled_names.get();
                counter.pre_increment();
                self.counters_.mangled_names.set(counter);
            }
        }
        let key = complete.virtuals.get().must().key_function.get();
        let binding = if crate::compat::cpp_try!(self.entity_locality(&complete.base))
            != Locality::External
        {
            SBM_INTERNAL
        } else if key.is_some_and(|key| !key.is_inline.get()) {
            SBM_STRONG
        } else {
            SBM_WEAK
        };
        let context = TableContext {
            complete,
            cls,
            offset,
            construction: true,
        };
        let mut owners = Vec::new();
        let mut targets = Vec::new();
        for s in 0..segment_count {
            if s != 0
                && (crate::compat::cpp_try!(self.construction_owner(complete, cls, offset, s)) != s
                    || !VttSegment(&segments[s as usize], s))
            {
                continue;
            }
            crate::compat::cpp_try!(vector::push(&mut owners, s));
            let own = &segments[s as usize];
            let own_class = own.cls.get().must();
            crate::compat::cpp_try!(self.analyzer().virtual_slots(own_class));
            let facts = own_class.virtuals.get().must();
            let slots_of = facts.vtable_slice();
            for slot in 0..facts.vtable_size() {
                let entry = &entries[own.first_entry.wrapping_add(slot) as usize];
                let adjustment =
                    crate::compat::cpp_try!(self.construction_adjustment(&context, s, slot));
                let target = crate::compat::cpp_try!(self.table_entry(
                    entry.function.get().must(),
                    entry.kind,
                    adjustment,
                    (binding.0, slots_of[slot as usize].adjusted.get().must()),
                    own_class,
                    false,
                ));
                crate::compat::cpp_try!(vector::push(&mut targets, target));
            }
        }
        let information = crate::compat::cpp_try!(self.typeinfo_symbol(cls, false));
        let base = crate::compat::cpp_try!(self.class_spelling(cls));
        let number = crate::compat::cpp_try!(decimal::unsigned(offset));
        let mut prefix = crate::compat::cpp_try!(self.class_spelling(complete));
        crate::compat::cpp_try!(prefix.append(b"____construction__"));
        crate::compat::cpp_try!(prefix.append(base.as_bytes()));
        crate::compat::cpp_try!(prefix.append(b"__"));
        crate::compat::cpp_try!(prefix.append(number.as_bytes()));
        drop(number);
        let mut metadata = SymbolMetadata::default();
        metadata.facts.binding = SBM_INTERNAL;
        let mut first = self.program_.data_items_len() as u32;
        let mut position = 0i64;
        let mut next = 0;
        for &s in &owners {
            let rows = crate::compat::cpp_try!(self.row_count(Some(group), s));
            let own_class = segments[s as usize].cls.get().must();
            let size = own_class.virtuals.get().must().vtable_size();
            crate::compat::cpp_try!(self.table_rows(&context, s));
            let at =
                crate::compat::cpp_try!(self.construction_segment_offset(complete, cls, offset, s));
            crate::compat::cpp_try!(self.data_item(&ScalarItem(
                AbiWordType(self.program_.target()).kind(),
                offset.wrapping_sub(at),
            )));
            crate::compat::cpp_try!(self.data_item(&AddressItem(&self.program_, information, 0)));
            for _ in 0..size {
                crate::compat::cpp_try!(self.data_item(&EntryItem(&self.program_, targets[next])));
                next += 1;
            }
            let target = self.program_.target();
            let word = i64::from(cxx_abi(target).word_bytes);
            {
                let stored = position
                    .wrapping_add(i64::from(AbiTableHeaderBytes(target)) + word * i64::from(rows));
                let at_index = slots.wrapping_add(s) as usize;
                self.construction_points_.set_at(at_index, stored);
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.counters_
                    .vtables
                    .set(self.counters_.vtables.get().wrapping_add(1));
            }
            #[cfg(feature = "telemetry-off")]
            {
                {
                    let mut counter = self.counters_.vtables.get();
                    counter.pre_increment();
                    self.counters_.vtables.set(counter);
                }
            }
            if self.object_mode_.get() {
                position = position
                    .wrapping_add(word * i64::from(rows.wrapping_add(2).wrapping_add(size)));
                continue;
            }
            let mut spelling =
                crate::compat::cpp_try!(ByteString::concat(prefix.as_bytes(), b"__s"));
            let number = crate::compat::cpp_try!(decimal::unsigned(s as u64));
            crate::compat::cpp_try!(spelling.append(number.as_bytes()));
            drop(number);
            crate::compat::cpp_try!(spelling.append(b"__vtable"));
            let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            drop(spelling);
            if s == 0 {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(symbol as usize, stored);
            }
            self.construction_symbols_
                .set_at(slots.wrapping_add(s) as usize, symbol);
            crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
            first = self.program_.data_items_len() as u32;
        }
        if self.object_mode_.get() {
            let spelling =
                crate::compat::cpp_try!(ByteString::concat(prefix.as_bytes(), b"__vtable"));
            let symbol = crate::compat::cpp_try!(self.new_symbol(spelling.as_bytes()));
            drop(spelling);
            {
                let stored = crate::compat::cpp_try!(self.local_object(object.as_bytes(), false));
                self.symbol_objects_.set_at(symbol as usize, stored);
            }
            crate::compat::cpp_try!(self.define_data(symbol, first, metadata));
            for &s in &owners {
                self.construction_symbols_
                    .set_at(slots.wrapping_add(s) as usize, symbol);
            }
        }
        for s in 0..segment_count {
            let owner = crate::compat::cpp_try!(self.construction_owner(complete, cls, offset, s));
            let symbol = self
                .construction_symbols_
                .at(slots.wrapping_add(owner) as usize);
            let point = self
                .construction_points_
                .at(slots.wrapping_add(owner) as usize);
            self.construction_symbols_
                .set_at(slots.wrapping_add(s) as usize, symbol);
            self.construction_points_
                .set_at(slots.wrapping_add(s) as usize, point);
        }
        Ok(TableAddress {
            symbol: self
                .construction_symbols_
                .at(slots.wrapping_add(segment) as usize),
            addend: self
                .construction_points_
                .at(slots.wrapping_add(segment) as usize),
        })
    }

    #[inline(never)]
    pub fn table_rows(
        &self,
        context: &TableContext<'u>,
        segment: u32,
    ) -> Result<(), SymbolFailure> {
        let Some(group) = context.cls.virtuals.get().and_then(|v| v.group.get()) else {
            return Ok(());
        };
        let count = crate::compat::cpp_try!(self.itanium_table_rows(group, segment));
        let start = crate::compat::cpp_try!(self.itanium_row_values(context, segment));
        let mut i = count;
        while i != 0 {
            i -= 1;
            let value = self.itanium_row_values_.at(start + i as usize);
            crate::compat::cpp_try!(self.data_item(&ScalarItem(
                AbiWordType(self.program_.target()).kind(),
                value as u64,
            )));
        }
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn virtual_base_address(
        &self,
        object: Value,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<Value, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = AbiWordType(self.program_.target());
        let own_this = (self.tables_pending_.get()
            || self.vtt_param_.get().kind != ValueKind::None)
            && self
                .function()
                .must()
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .is_some_and(|owner_cls| ptr::eq(cls, owner_cls))
            && self.is_this_value(object);
        if own_this && self.vtt_param_.get().kind != ValueKind::None {
            let offset = crate::compat::cpp_try!(self.construction_row(cls, base));
            return Ok(crate::compat::cpp_try!(self.index(i8, 0, object, &offset)).value);
        }
        if own_this {
            let bits = crate::compat::cpp_try!(self.lowering_.virtual_base_offset(cls, base));
            let offset = crate::compat::cpp_try!(self.integer(i64, bits));
            return Ok(crate::compat::cpp_try!(self.index(i8, 0, object, &offset)).value);
        }
        let mut vptr: Place = crate::compat::zeroed::zeroed();
        vptr.storage = object;
        let mut row: Place = crate::compat::zeroed::zeroed();
        // The pinned GNU call evaluates the offset argument before the
        // nested load argument; retain both allocation/IR boundaries.
        let bits = crate::compat::cpp_try!(self.lowering_.vbase_row_offset(cls, Some(base))) as u64;
        let offset = crate::compat::cpp_try!(self.integer(i64, bits));
        let table = crate::compat::cpp_try!(self.load(pointer, &vptr)).value;
        row.storage = crate::compat::cpp_try!(self.index(i8, 0, table, &offset)).value;
        let offset = crate::compat::cpp_try!(self.load(i64, &row));
        Ok(crate::compat::cpp_try!(self.index(i8, 0, object, &offset)).value)
    }

    pub fn is_this_value(&self, object: Value) -> bool {
        let mut i = self.this_values_.len();
        while i != 0 {
            i -= 1;
            if self.this_values_.at(i).kind == object.kind
                && self.this_values_.at(i).index == object.index
            {
                return true;
            }
        }
        false
    }

    pub fn construction_table(&self) -> Result<RValue, EmissionFailure> {
        let block = self.builder_.insertion_block();
        if self.vtt_table_block_.get() != block || self.terminated_.get() {
            let mut entry: Place = crate::compat::zeroed::zeroed();
            entry.storage = self.vtt_param_.get();
            let pointer = self.program_.pointer_type();
            {
                let stored = crate::compat::cpp_try!(self.load(pointer, &entry));
                self.vtt_table_.set(stored);
            }
            {
                let stored = self.builder_.insertion_block();
                self.vtt_table_block_.set(stored);
            }
            self.vtt_rows_.clear();
        }
        Ok(self.vtt_table_.get())
    }

    pub fn construction_row(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
    ) -> Result<RValue, EmissionFailure> {
        let table = crate::compat::cpp_try!(self.construction_table());
        for i in 0..self.vtt_rows_.len() {
            let known = self.vtt_rows_.at(i);
            if ptr::eq(known.0, base) {
                return Ok(known.1);
            }
        }
        let mut row: Place = crate::compat::zeroed::zeroed();
        let bits = crate::compat::cpp_try!(self.lowering_.vbase_row_offset(cls, Some(base))) as u64;
        let offset =
            crate::compat::cpp_try!(self.integer(AbiWordType(self.program_.target()), bits));
        row.storage = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            0,
            table.value,
            &offset,
        ))
        .value;
        let offset = crate::compat::cpp_try!(self.load(AbiWordType(self.program_.target()), &row));
        crate::compat::cpp_try!(self.vtt_rows_.push((base, offset)));
        Ok(offset)
    }

    #[inline(never)]
    pub fn hidden_base_arguments(&self, base: usize, location: u32) -> Result<(), EmissionFailure> {
        if !self.hidden_base_.get().active {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a base-object constructor or destructor called outside a construction",
            ))
            .into());
        }
        {
            let mut value = self.hidden_base_.get();
            value.active = false;
            self.hidden_base_.set(value);
        }
        if !self.hidden_base_.get().vtt_pushed {
            let value = crate::compat::cpp_try!(self.hidden_vtt_value());
            crate::compat::cpp_try!(self.arguments_.with_mut(|args| {
                crate::compat::cpp_try!(vector::reserve_one(args));
                args.insert(base.wrapping_add(1), value);
                Ok::<(), BadAlloc>(())
            }));
        }
        {
            let mut value = self.hidden_base_.get();
            value.vtt_pushed = false;
            self.hidden_base_.set(value);
        }
        Ok(())
    }

    pub fn hidden_vtt_value(&self) -> Result<Value, EmissionFailure> {
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = AbiWordType(self.program_.target());
        if self.base_entry_ {
            if self.hidden_base_.get().vtt_index == 0 {
                return Ok(self.vtt_param_.get());
            }
            let offset = crate::compat::cpp_try!(self.integer(
                i64,
                u64::from(cxx_abi(self.program_.target()).word_bytes)
                    * u64::from(self.hidden_base_.get().vtt_index),
            ));
            return Ok(
                crate::compat::cpp_try!(self.index(i8, 0, self.vtt_param_.get(), &offset)).value,
            );
        }
        let current = self
            .function()
            .must()
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        // GNU evaluates the literal before the nested symbol/address demand.
        let offset = crate::compat::cpp_try!(self.integer(
            i64,
            u64::from(cxx_abi(self.program_.target()).word_bytes)
                * u64::from(self.hidden_base_.get().vtt_index),
        ));
        let symbol = crate::compat::cpp_try!(self.lowering_.vtt_symbol(current));
        let address = crate::compat::cpp_try!(self.address_of_symbol(symbol));
        Ok(crate::compat::cpp_try!(self.index(i8, 0, address, &offset)).value)
    }

    #[inline(never)]
    pub fn hidden_base_vtt(&self, location: u32) -> Result<(), EmissionFailure> {
        if !self.hidden_base_.get().active {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a base-object constructor or destructor called outside a construction",
            ))
            .into());
        }
        let value = crate::compat::cpp_try!(self.hidden_vtt_value());
        crate::compat::cpp_try!(self.arguments_.push(value));
        {
            let mut value = self.hidden_base_.get();
            value.vtt_pushed = true;
            self.hidden_base_.set(value);
        }
        Ok(())
    }

    pub fn virtual_base_object(
        &self,
        mut object: Value,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        if object.kind == ValueKind::None {
            object = crate::compat::cpp_try!(self.this_pointer(location));
        }
        let offset = crate::compat::cpp_try!(self.integer(AbiWordType(self.program_.target()), 0));
        let address = crate::compat::cpp_try!(self.virtual_base_address(object, cls, base));
        Ok(
            crate::compat::cpp_try!(self.index(Type::scalar(TypeKind::I8), 0, address, &offset,))
                .value,
        )
    }

    #[inline(never)]
    pub fn virtual_base_pointer(
        &self,
        value: &RValue,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        nonnull: bool,
        location: u32,
    ) -> Result<RValue, EmissionFailure> {
        let mut adjusted = RValue {
            r#type: value.r#type,
            value: Value::none(),
        };
        if nonnull {
            adjusted.value = crate::compat::cpp_try!(self.to_base(
                value.value,
                from,
                to,
                location,
                BaseAccess::Table,
            ));
            return Ok(adjusted);
        }
        let pointer = self.program_.pointer_type();
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Basecast, pointer)
        ));
        let null_block = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastNull));
        let adjust = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastAdjust));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::BasecastEnd));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        let condition =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, pointer, value, &zero));
        crate::compat::cpp_try!(self.branch(&condition, null_block, adjust));
        crate::compat::cpp_try!(self.place(null_block));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        crate::compat::cpp_try!(self.store(pointer, &zero, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(adjust));
        adjusted.value = crate::compat::cpp_try!(self.to_base(
            value.value,
            from,
            to,
            location,
            BaseAccess::Table,
        ));
        crate::compat::cpp_try!(self.store(pointer, &adjusted, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        self.load(pointer, &result)
    }
}
