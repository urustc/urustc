//! Translation of dev/src/sema/primary_bases.cpp. The original primary-base
//! choice, indirect-base discovery and claimant tree share layout's scratch.
#![forbid(unsafe_code)]
use super::analyzer_h::{Analyzer, AnalyzerFailure, ClaimEntry, ClaimFrame, ClaimNode};
use super::declaration_records_h::EmptyWalk;
use super::entity_records_h::{BaseClass, ClassEntity};
use super::layout_cpp::primary_base_queries::{Edge, PrimaryClass, Query};
use super::pointer_map_h::PointerMap;
use super::vtable_records_h::{VirtualBaseCount, VirtualBaseView};
use crate::compat::vector;
use std::ptr;

impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn itanium_primary(
        &self,
        cls: &'a ClassEntity,
        is_virtual: &mut bool,
    ) -> Result<Option<&'a ClassEntity>, AnalyzerFailure> {
        let cls = PrimaryClass::from_ref(cls);
        *is_virtual = false;
        let known = self.itanium_primary_index_.find(cls.as_ptr().cast());
        if known != PointerMap::kMissing {
            *is_virtual = known & 1 != 0;
            return Ok(if known >> 1 == 0 {
                None
            } else {
                Some(self.itanium_primaries_.at(((known >> 1) - 1) as usize))
            });
        }
        let mut primary: Option<&'a ClassEntity> = None;
        let mut virtual_below = false;
        let mut edge = cls.first_base();
        while let Some(base) = edge {
            if primary.is_some() {
                break;
            }
            virtual_below =
                virtual_below || base.is_virtual() || VirtualBaseCount(base.class().record()) != 0;
            if !base.is_virtual() && base.class().record().dynamic.get() {
                primary = Some(base.class().record());
            }
            edge = base.next();
        }
        if primary.is_none() && virtual_below {
            let query = Query::new(self);
            primary = query.virtual_primary(cls)?.map(PrimaryClass::record);
            *is_virtual = primary.is_some();
        }
        let mut index = 0u32;
        if let Some(primary_cls) = primary {
            self.itanium_primaries_.push(primary_cls)?;
            index = self.itanium_primaries_.len() as u32;
        }
        self.itanium_primary_index_.set(
            cls.as_ptr().cast(),
            index.wrapping_shl(1) | u32::from(*is_virtual),
        )?;
        Ok(primary)
    }
}

fn itanium_nearly_empty<'a>(
    query: &Query<'_, 'a>,
    cls: PrimaryClass<'a>,
) -> Result<bool, AnalyzerFailure> {
    let a = query.analyzer();
    if !cls.record().dynamic.get() {
        return Ok(false);
    }
    let known = a.itanium_nearly_empty_.find(cls.as_ptr().cast());
    if known != PointerMap::kMissing {
        return Ok(known == 2);
    }
    let mut size = 0;
    let mut alignment = 0;
    let nearly = query.class_size(cls, &mut size, &mut alignment)?
        && cls.record().nvsize.get() == u64::from(a.types_.layout().pointer_bytes);
    a.itanium_nearly_empty_
        .set(cls.as_ptr().cast(), if nearly { 2 } else { 1 })?;
    Ok(nearly)
}

#[cold]
#[inline(never)]
pub(super) fn itanium_virtual_primary<'a>(
    query: &Query<'_, 'a>,
    cls: PrimaryClass<'a>,
) -> Result<Option<PrimaryClass<'a>>, AnalyzerFailure> {
    let a = query.analyzer();
    let mut below = Vec::new();
    let mut reached_virtually = Vec::new();
    {
        a.itanium_seen_.clear();
        query.reset_class_stack(cls)?;
        while !a.itanium_stack_.is_empty() {
            let top = query.take_class_stack_top();
            let mut base = top.first_base();
            while let Some(edge) = base {
                let next = edge.class();
                let mark = a.itanium_seen_.find(next.as_ptr().cast());
                let now = (if mark == PointerMap::kMissing {
                    0
                } else {
                    mark
                }) | if edge.is_virtual() { 2 } else { 1 };
                if edge.is_virtual() && (mark == PointerMap::kMissing || mark & 2 == 0) {
                    vector::push(&mut reached_virtually, next)?;
                }
                a.itanium_seen_.set(next.as_ptr().cast(), now)?;
                if mark != PointerMap::kMissing {
                    base = edge.next();
                    continue;
                }
                vector::push(&mut below, next)?;
                query.push_class_stack(next)?;
                base = edge.next();
            }
        }
    }
    for &next in &reached_virtually {
        itanium_nearly_empty(query, next)?;
    }
    let mut indirect = Vec::new();
    for &next in &below {
        let mut virtual_primary = false;
        let own = if VirtualBaseCount(next.record()) != 0 {
            query.demand_primary(next, &mut virtual_primary)?
        } else {
            None
        };
        if let Some(own) = own.filter(|_| virtual_primary) {
            vector::push(&mut indirect, own)?;
        }
    }
    a.itanium_seen_.clear();
    for &entry in &indirect {
        a.itanium_seen_.set(entry.as_ptr().cast(), 1)?;
    }
    a.itanium_expanded_.clear();
    let mut first = None;
    a.itanium_walk_.clear();
    let mut base = cls.first_base();
    while let Some(edge) = base {
        query.push_walk(edge)?;
        base = edge.next();
    }
    a.itanium_walk_.reverse_tail(0);
    while !a.itanium_walk_.is_empty() {
        let base = query.take_walk_top();
        let next = base.class();
        if base.is_virtual() && itanium_nearly_empty(query, next)? {
            if a.itanium_seen_.find(next.as_ptr().cast()) == PointerMap::kMissing {
                return Ok(Some(next));
            }
            if first.is_none() {
                first = Some(next);
            }
        }
        if a.itanium_expanded_.find(next.as_ptr().cast()) != PointerMap::kMissing {
            continue;
        }
        a.itanium_expanded_.set(next.as_ptr().cast(), 1)?;
        let mark = a.itanium_walk_.len();
        let mut step = next.first_base();
        while let Some(edge) = step {
            query.push_walk(edge)?;
            step = edge.next();
        }
        a.itanium_walk_.reverse_tail(mark);
    }
    Ok(first)
}

pub(super) fn layout_primary<'a>(
    query: Query<'_, 'a>,
    entity: PrimaryClass<'a>,
) -> Result<Option<&'a BaseClass>, AnalyzerFailure> {
    let mut base = entity.first_base();
    while let Some(edge) = base {
        if !edge.is_virtual() && edge.class().record().dynamic.get() {
            return Ok(Some(edge.record()));
        }
        base = edge.next();
    }
    let mut is_virtual = false;
    let Some(primary) = query.demand_primary(entity, &mut is_virtual)? else {
        return Ok(None);
    };
    for entry in VirtualBaseView(entity.record()) {
        let base_record = entry.base_record();
        if ptr::eq(base_record.class(), primary.record()) {
            return Ok(Some(base_record));
        }
    }
    Ok(None)
}

pub(super) fn indirect_primaries<'a>(
    query: Query<'_, 'a>,
    entity: PrimaryClass<'a>,
) -> Result<bool, AnalyzerFailure> {
    let a = query.analyzer();
    let mut below = Vec::new();
    a.itanium_seen_.clear();
    query.reset_class_stack(entity)?;
    while !a.itanium_stack_.is_empty() {
        let top = query.take_class_stack_top();
        let mut base = top.first_base();
        while let Some(edge) = base {
            let next = edge.class();
            if VirtualBaseCount(next.record()) == 0
                || a.itanium_seen_.find(next.as_ptr().cast()) != PointerMap::kMissing
            {
                base = edge.next();
                continue;
            }
            a.itanium_seen_.set(next.as_ptr().cast(), 1)?;
            query.push_class_stack(next)?;
            vector::push(&mut below, next)?;
            base = edge.next();
        }
    }
    let mut primaries = Vec::new();
    for &next in &below {
        let mut is_virtual = false;
        if let Some(primary) = query.demand_primary(next, &mut is_virtual)?
            && is_virtual
        {
            vector::push(&mut primaries, primary)?;
        }
    }
    a.indirect_primary_set_.clear();
    for &primary in &primaries {
        a.indirect_primary_set_.set(primary.as_ptr().cast(), 1)?;
    }
    Ok(!primaries.is_empty())
}

pub(super) fn has_indirect_primaries<'a>(
    query: Query<'_, 'a>,
    entity: PrimaryClass<'a>,
) -> Result<bool, AnalyzerFailure> {
    let a = query.analyzer();
    query.reset_indirect_stack(entity)?;
    while !a.has_indirect_stack_.is_empty() {
        let top = query.indirect_stack_top();
        if a.has_indirect_.find(top.as_ptr().cast()) != PointerMap::kMissing {
            a.has_indirect_stack_.pop();
            continue;
        }
        let waiting = a.has_indirect_stack_.len();
        let mut any = false;
        let mut base = top.first_base();
        while let Some(edge) = base {
            let next = edge.class();
            if VirtualBaseCount(next.record()) == 0 {
                base = edge.next();
                continue;
            }
            let known = a.has_indirect_.find(next.as_ptr().cast());
            if known == PointerMap::kMissing {
                query.push_indirect_stack(next)?;
                base = edge.next();
                continue;
            }
            let mut is_virtual = false;
            query.demand_primary(next, &mut is_virtual)?;
            any = any || known == 2 || is_virtual;
            base = edge.next();
        }
        if a.has_indirect_stack_.len() != waiting {
            continue;
        }
        a.has_indirect_
            .set(top.as_ptr().cast(), if any { 2 } else { 1 })?;
        a.has_indirect_stack_.pop();
    }
    Ok(a.has_indirect_.find(entity.as_ptr().cast()) == 2)
}

pub(super) fn claim_primaries<'a>(
    query: Query<'_, 'a>,
    entity: PrimaryClass<'a>,
    location: u32,
) -> Result<(), AnalyzerFailure> {
    let a = query.analyzer();
    a.claim_nodes_.clear();
    a.claim_frames_.clear();
    a.claim_virtual_nodes_.clear();
    a.claimants_.clear();
    let enter = |edge: Edge<'a>, parent: u32| -> Result<(), AnalyzerFailure> {
        let cls = edge.class();
        if edge.is_virtual()
            && a.claim_virtual_nodes_.find(cls.as_ptr().cast()) != PointerMap::kMissing
        {
            return Ok(());
        }
        let node = a.claim_nodes_.len() as u32;
        a.claim_nodes_.push(ClaimNode {
            cls: cls.record(),
            edge: Some(edge.record()),
            parent,
        })?;
        if edge.is_virtual() {
            a.claim_virtual_nodes_.set(cls.as_ptr().cast(), node)?;
        }
        let mut claim_after: Option<&'a ClassEntity> = None;
        let mut is_virtual = false;
        let primary = if VirtualBaseCount(cls.record()) != 0 {
            query.demand_primary(cls, &mut is_virtual)?
        } else {
            None
        };
        if let Some(primary) = primary.filter(|_| is_virtual) {
            let primary_ptr = primary.as_ptr();
            if a.claim_virtual_nodes_.find(primary_ptr.cast()) == PointerMap::kMissing {
                claim_after = Some(primary.record());
            } else if a.claimants_.find(primary_ptr.cast()) == PointerMap::kMissing {
                a.claimants_.set(primary_ptr.cast(), node)?;
            }
        }
        a.claim_frames_.push(ClaimFrame {
            node,
            next: cls.first_base().map(Edge::record),
            claim_after,
        })?;
        Ok(())
    };
    let mut base = entity.first_base();
    while let Some(edge) = base {
        enter(edge, PointerMap::kMissing)?;
        while !a.claim_frames_.is_empty() {
            let i = a.claim_frames_.len() - 1;
            if let Some(edge) = query.advance_claim_frame(i) {
                a.spend_layout_work(location)?;
                enter(edge, a.claim_frames_.at(i).node)?;
                continue;
            }
            let frame = a.claim_frames_.at(i);
            if let Some(claim_after) = frame.claim_after {
                a.claimants_
                    .set(ptr::from_ref(claim_after).cast(), frame.node)?;
            }
            a.claim_frames_.pop();
        }
        base = edge.next();
    }
    let mut is_virtual = false;
    if let Some(own) = query.demand_primary(entity, &mut is_virtual)?
        && is_virtual
    {
        a.claimants_
            .set(own.as_ptr().cast(), PointerMap::kMissing)?;
    }
    Ok(())
}

pub(super) fn plan_claims<'a>(
    query: Query<'_, 'a>,
    entity: PrimaryClass<'a>,
    primary: Option<&'a BaseClass>,
) -> Result<(), AnalyzerFailure> {
    let a = query.analyzer();
    a.claim_vbases_.clear();
    for (i, entry) in VirtualBaseView(entity.record()).iter().enumerate() {
        a.claim_vbases_
            .set(ptr::from_ref(entry.base_record().class()).cast(), i as u32)?;
    }
    a.claim_heads_.clear();
    a.claim_entries_.clear();
    for item in VirtualBaseView(entity.record()) {
        let entry = item.base_record();
        let shared = entry.class();
        let shared_ptr = ptr::from_ref(shared);
        let claimant = a.claimants_.find(shared_ptr.cast());
        if primary.is_some_and(|p| ptr::eq(entry, p))
            || a.indirect_primary_set_.find(shared_ptr.cast()) == PointerMap::kMissing
            || claimant == PointerMap::kMissing
        {
            continue;
        }
        let mut relative = 0u64;
        let mut resolver: Option<&'a BaseClass> = None;
        let mut node = claimant;
        let mut steps = 0u32;
        while resolver.is_none() && (steps as usize) <= a.claim_nodes_.len() {
            let (item, edge) = query.claim_node(node as usize);
            if !edge.is_virtual() {
                relative = relative.wrapping_add(edge.offset());
                if item.parent == PointerMap::kMissing {
                    resolver = Some(edge.record());
                } else {
                    node = item.parent;
                }
                steps = steps.wrapping_add(1);
                continue;
            }
            let item_cls_ptr = ptr::from_ref(item.cls);
            let holder = VirtualBaseView(entity.record())
                [a.claim_vbases_.find(item_cls_ptr.cast()) as usize]
                .base_record();
            let next = a.claimants_.find(item_cls_ptr.cast());
            if primary.is_some_and(|p| ptr::eq(holder, p))
                || a.indirect_primary_set_.find(item_cls_ptr.cast()) == PointerMap::kMissing
                || next == PointerMap::kMissing
            {
                resolver = Some(holder);
            } else {
                node = next;
            }
            steps = steps.wrapping_add(1);
        }
        let Some(resolver) = resolver else {
            continue;
        };
        let resolver_ptr = ptr::from_ref(resolver);
        let head = a.claim_heads_.find(resolver_ptr.cast());
        a.claim_heads_
            .set(resolver_ptr.cast(), a.claim_entries_.len() as u32)?;
        a.claim_entries_.push(ClaimEntry {
            vbase: entry,
            relative,
            next: head,
        })?;
    }
    Ok(())
}

pub(super) fn claimed_conflict(
    query: Query<'_, '_>,
    resolver: &BaseClass,
    offset: u64,
    location: u32,
) -> Result<bool, AnalyzerFailure> {
    let a = query.analyzer();
    let mut k = a.claim_heads_.find(ptr::from_ref(resolver).cast());
    while k != PointerMap::kMissing {
        let (item, edge) = query.claim_entry(k as usize);
        if query.empty_subobjects(
            edge.class(),
            offset.wrapping_add(item.relative),
            EmptyWalk::Conflict,
            location,
        )? {
            return Ok(true);
        }
        k = a.claim_entries_.at(k as usize).next;
    }
    Ok(false)
}

pub(super) fn record_claimed(
    query: Query<'_, '_>,
    resolver: &BaseClass,
    offset: u64,
    walk: EmptyWalk,
    location: u32,
) -> Result<(), AnalyzerFailure> {
    let a = query.analyzer();
    let mut k = a.claim_heads_.find(ptr::from_ref(resolver).cast());
    while k != PointerMap::kMissing {
        let (item, edge) = query.claim_entry(k as usize);
        edge.set_offset(offset.wrapping_add(item.relative));
        query.empty_subobjects(edge.class(), edge.offset(), walk, location)?;
        k = a.claim_entries_.at(k as usize).next;
    }
    Ok(())
}
