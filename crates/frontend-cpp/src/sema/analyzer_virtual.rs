//! Translation of dev/src/sema/analyzer_virtual.cpp.
//! Original virtual declaration, override, completion, table and query bodies.
//! External semantic phases retain their own mapped owners and readiness.
#![forbid(unsafe_code)]

use super::analyzer_h::{
    Analyzer, AnalyzerFailure, GroupSubobject, Message, OverrideStep, PendingOverride,
};
use super::analyzer_keys_h::{ChainKey, VirtualBaseKey};
use super::ast_expressions_h::LiteralExpr;
use super::ast_types_h::{FunctionQualifierKind, Initializer, InitializerKind};
use super::conversions_h::ClassOfRef;
use super::declaration_records_h::{DeclaratorInfo, Specifiers};
use super::entity_records_h::{BaseClass, ClassEntity};
use super::function_records_h::FunctionEntity;
use super::lookup_h::LookupFilter;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::{BindingKind, ScopeKind};
use super::semantic_types_h::{Type, TypeKind};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::{
    SlotKind, VirtualBaseView, VirtualFacts, VirtualSlot, VtableEntry, VtableGroup, VtableSegment,
};
use crate::compat::BadAlloc;
use crate::compat::arena_h::ArenaNode;
use crate::compat::arena_slice::ArenaSlice;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, RefNode};
use std::ptr;

fn HasVirtualBase(cls: &ClassEntity, base: &ClassEntity) -> bool {
    VirtualBaseView(cls)
        .iter()
        .any(|vb| ptr::eq(vb.base_record().class(), base))
}

fn NonVirtualPrimary(cls: &ClassEntity) -> Option<&ClassEntity> {
    let primary = cls.virtuals.get().must().primary_base.get()?;
    if !primary.is_virtual.get() {
        Some(primary.class())
    } else {
        None
    }
}

fn NonVirtualBaseOffset(derived: &ClassEntity, base: &ClassEntity, offset: &mut u64) -> bool {
    if ptr::eq(derived, base) {
        *offset = 0;
        return true;
    }
    let mut edge = derived.bases.get();
    while let Some(current) = edge {
        let mut below = 0u64;
        if !current.is_virtual.get() && NonVirtualBaseOffset(current.class(), base, &mut below) {
            *offset = current.offset.get().wrapping_add(below);
            return true;
        }
        edge = current.next.get();
    }
    false
}

fn IsPureSpecifier(initializer: Option<RefNode<'_, Initializer>>) -> bool {
    let Some(initializer) = initializer else {
        return false;
    };
    if initializer.kind != InitializerKind::Assign {
        return false;
    }
    let Some(e) = initializer.expression.get() else {
        return false;
    };
    let Some(literal) = e.downcast::<LiteralExpr>() else {
        return false;
    };
    literal.spelling.bytes() == b"0"
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_abstract_object(
        &self,
        r#type: Option<&'a Type>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(mut ty) = r#type else {
            return Ok(true);
        };
        while ty.kind == TypeKind::Array {
            ty = ty.element_type().must();
        }
        let entity = if ty.is_reference() {
            None
        } else {
            ClassOfRef(ty)
        };
        if let Some(entity) = entity
            && entity.complete.get()
            && let Some(virtuals) = entity.virtuals.get()
            && virtuals.pure_count() != 0
        {
            return self.substitution_error(
                location,
                Message::new(c"an object of an abstract class type"),
                false,
            );
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn virtual_slots(
        &self,
        entity: &'a ClassEntity,
    ) -> Result<*const VirtualSlot, BadAlloc> {
        let Some(facts) = entity.virtuals.get() else {
            return Ok(ptr::null());
        };
        if facts.has_vtable() || facts.vtable_size() == 0 {
            return Ok(facts.vtable_ptr());
        }
        self.slot_chain_.clear();
        let mut cls = Some(entity);
        while let Some(class) = cls
            && let Some(virtuals) = class.virtuals.get()
            && !virtuals.has_vtable()
            && virtuals.vtable_size() != 0
        {
            crate::compat::cpp_try!(self.slot_chain_.push(class));
            cls = virtuals.primary_base.get().map(BaseClass::class);
        }
        self.slot_work_.clear_drafts();
        let tail = self.slot_chain_.last().must();
        let above = tail.virtuals.get().must().primary_base.get();
        let built = above.and_then(|base| base.class().virtuals.get());
        if let Some(built) = built
            && built.has_vtable()
        {
            let slice = built.vtable_slice();
            crate::compat::cpp_try!(self.slot_work_.reserve_move(slice.len()));
            for slot in slice {
                crate::compat::cpp_try!(self.slot_work_.push_non_drop(DraftVal::copy_of(slot)));
            }
        }
        for i in (0..self.slot_chain_.len()).rev() {
            let cls = self.slot_chain_.at(i);
            let own = cls.virtuals.get().must();
            let vtable_size = own.vtable_size();
            // std::vector::resize value-initializes the trivial aggregate.
            crate::compat::cpp_try!(self.slot_work_.resize_drafts_zeroed(vtable_size as usize));
            let mut next_binding = cls.scope.get().must().bindings.get();
            while let Some(binding) = next_binding {
                if binding.kind == BindingKind::Function
                    && binding.entity.get().must().owner.ptr() == cls.scope.ptr()
                {
                    let function = binding.entity.get_as::<FunctionEntity>().must();
                    self.place_virtual(function);
                }
                next_binding = binding.next.get();
            }
            for member in [
                cls.destructor.get(),
                cls.copy_assignment.get(),
                cls.move_assignment.get(),
            ] {
                if let Some(member) = member
                    && member.implicit.get()
                {
                    self.place_virtual(member);
                }
            }
            if i != 0 && own.key_function.get().is_some_and(|key| !key.defined.get()) {
                continue;
            }
            let slots = crate::compat::cpp_try!(
                self.arena_
                    .alloc_draft_slice_with(vtable_size as usize, |idx| self
                        .slot_work_
                        .copy_at(idx),)
            )
            .publish_cell_slice();
            self.arena_
                .own_ref(own)
                .set_packed_cell_slice(|f| &f.vtable, slots);
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.graph_.virtual_slots.set(
                    self.graph_
                        .virtual_slots
                        .get()
                        .wrapping_add(u64::from(vtable_size)),
                );
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.graph_
                    .virtual_slots
                    .update(|mut counter| *counter.add_value(u64::from(vtable_size)));
            }
        }
        Ok(facts.vtable_ptr())
    }

    fn virtual_slots_slice(&self, entity: &'a ClassEntity) -> Result<&'a [VirtualSlot], BadAlloc> {
        let Some(facts) = entity.virtuals.get() else {
            return Ok(&[]);
        };
        if !facts.has_vtable() && facts.vtable_size() != 0 {
            crate::compat::cpp_try!(self.virtual_slots(entity));
        }
        Ok(facts.vtable_slice())
    }

    pub(super) fn place_virtual(&self, function: &'a FunctionEntity) {
        if !function.is_virtual.get() {
            return;
        }
        let kind = if function.destructor.get() {
            SlotKind::CompleteDestructor
        } else {
            SlotKind::Function
        };
        if function
            .overridden
            .get()
            .is_none_or(|overridden| overridden.vtable_slot() != function.vtable_slot())
        {
            self.slot_work_
                .update_draft_at(function.vtable_slot() as usize, |slot| {
                    slot.set_value_link_ref(|s| &s.introducer, Some(function));
                });
            if function.destructor.get() {
                self.slot_work_.update_draft_at(
                    function.vtable_slot().wrapping_add(1) as usize,
                    |slot| {
                        slot.set_value_link_ref(|s| &s.introducer, Some(function));
                    },
                );
            }
        }
        let mut overridden: Option<&'a FunctionEntity> = Some(function);
        while let Some(current) = overridden {
            let slot = current.vtable_slot();
            let mut existing = self.slot_work_.copy_at(slot as usize);
            let introducer = existing
                .as_view()
                .value_link_ref(|s| &s.introducer)
                .unwrap_or(current);
            let adjusted = if slot == function.vtable_slot() {
                function
            } else {
                existing
                    .as_view()
                    .value_link_ref(|s| &s.adjusted)
                    .unwrap_or(introducer)
            };
            let mut primary = DraftVal::<'a, VirtualSlot>::zeroed();
            primary.set_value_link_ref(|s| &s.function, Some(function));
            primary.set(|s| &s.kind, kind);
            primary.set_value_link_ref(|s| &s.introducer, Some(introducer));
            primary.set_value_link_ref(|s| &s.adjusted, Some(adjusted));
            self.slot_work_.set_draft_at(slot as usize, primary);
            if function.destructor.get() {
                let mut deleting = DraftVal::<'a, VirtualSlot>::zeroed();
                deleting.set_value_link_ref(|s| &s.function, Some(function));
                deleting.set(|s| &s.kind, SlotKind::DeletingDestructor);
                deleting.set_value_link_ref(|s| &s.introducer, Some(introducer));
                deleting.set_value_link_ref(|s| &s.adjusted, Some(adjusted));
                self.slot_work_
                    .set_draft_at(slot.wrapping_add(1) as usize, deleting);
            }
            overridden = introducer.overridden.get();
        }
    }

    pub(super) fn declared_overrider(
        &self,
        cls: &'a ClassEntity,
        function: &FunctionEntity,
    ) -> Option<ArenaNode<'a, FunctionEntity>> {
        if function.destructor.get() {
            return cls.destructor.handle().map(|h| self.arena_.own_graph(h));
        }
        let scope = cls.scope.get().must();
        let node = self.names_.overload(
            scope,
            function.base.name.borrow().must(),
            function.signature.ptr(),
            ptr::null(),
        );
        if let Some(node) = node {
            let found = node
                .get_same_link(|n| &n.binding)
                .must()
                .get_same_link(|b| &b.entity)
                .must()
                .cast::<FunctionEntity>();
            let found_ref = found.as_ref();
            if found_ref.base.owner.ptr() == cls.scope.ptr()
                && !found_ref.templated.get()
                && found_ref.is_virtual.get()
            {
                return Some(found);
            }
        }
        for member_handle in [cls.copy_assignment.handle(), cls.move_assignment.handle()]
            .into_iter()
            .flatten()
        {
            let m = member_handle.get();
            if m.implicit.get()
                && m.is_virtual.get()
                && m.base.name.ptr() == function.base.name.ptr()
                && m.signature.ptr() == function.signature.ptr()
            {
                return Some(self.arena_.own_graph(member_handle));
            }
        }
        None
    }

    pub(super) fn vtable_group(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        let facts_node = entity.get_same_link(|c| &c.virtuals).must();
        let facts = facts_node.as_ref();
        self.group_segments_.clear_drafts();
        self.group_entries_.clear_drafts();
        let own = crate::compat::cpp_try!(self.virtual_slots_slice(entity_ref));
        let mut head = DraftVal::<'a, VtableSegment>::zeroed();
        head.set_value_link_ref(|s| &s.cls, Some(entity_ref));
        crate::compat::cpp_try!(self.group_segments_.push_non_drop(head));
        for slot in &own[..facts.vtable_size() as usize] {
            let mut entry = DraftVal::<'a, VtableEntry>::zeroed();
            entry.set_value_link_ref(|e| &e.function, slot.function.get());
            entry.set(|e| &e.kind, slot.kind);
            crate::compat::cpp_try!(self.group_entries_.push_non_drop(entry));
        }
        let mut base = entity_ref.bases.get();
        while let Some(edge) = base {
            let cls = edge.class();
            if cls.dynamic.get() && !edge.is_virtual.get() {
                if ptr::from_ref(edge) == facts.primary_base.ptr().cast_const() {
                    crate::compat::cpp_try!(self.group_splice(Some(entity_ref), cls, 0, true));
                } else {
                    let segment = self.group_segments_.len() as u32;
                    let first_entry = self.group_entries_.len() as u32;
                    let mut seg = DraftVal::<'a, VtableSegment>::zeroed();
                    seg.set_value_link_ref(|s| &s.cls, Some(cls));
                    seg.set_value_link_ref(|s| &s.base, Some(edge));
                    seg.set(|s| &s.first_entry, first_entry);
                    crate::compat::cpp_try!(self.group_segments_.push_non_drop(seg));
                    crate::compat::cpp_try!(self.group_slots(Some(entity_ref), cls, segment));
                    crate::compat::cpp_try!(self.group_below(Some(entity_ref), cls, segment, 0));
                }
            }
            base = edge.next.get();
        }
        for vb in VirtualBaseView(entity_ref) {
            let edge = vb.base_record();
            let cls = edge.class();
            if !cls.dynamic.get() {
                continue;
            }
            let segment = self.group_segments_.len() as u32;
            let first_entry = self.group_entries_.len() as u32;
            let mut seg = DraftVal::<'a, VtableSegment>::zeroed();
            seg.set_value_link_ref(|s| &s.cls, Some(cls));
            seg.set_value_link_ref(|s| &s.base, Some(edge));
            seg.set(|s| &s.first_entry, first_entry);
            seg.set(|s| &s.within, segment);
            crate::compat::cpp_try!(self.group_segments_.push_non_drop(seg));
            crate::compat::cpp_try!(self.group_slots(None, cls, segment));
            crate::compat::cpp_try!(self.group_below(None, cls, segment, segment));
        }
        crate::compat::cpp_try!(self.group_outside(location));
        crate::compat::cpp_try!(self.share_virtual_primaries(entity_ref, location));
        let mut pure = 0u32;
        for i in 0..self.group_entries_.len() {
            let entry = self.group_entries_.copy_at(i);
            pure = pure.wrapping_add(u32::from(entry.function.get().must().pure.get()));
        }
        facts.set_pure_count(pure);
        let stored_segments =
            crate::compat::cpp_try!(self.group_segments_.copy_drafts_to_arena(self.arena_));
        let stored_entries =
            crate::compat::cpp_try!(self.group_entries_.copy_drafts_to_arena(self.arena_));
        let group = crate::compat::cpp_try!(VtableGroup::alloc_in(
            self.arena_,
            stored_segments,
            stored_entries,
        ));
        facts_node.set_link(|f| &f.group, Some(group));
        Ok(())
    }

    pub(super) fn group_slots(
        &self,
        top: Option<&'a ClassEntity>,
        cls: &'a ClassEntity,
        segment: u32,
    ) -> Result<(), BadAlloc> {
        let slots = crate::compat::cpp_try!(self.virtual_slots_slice(cls));
        let size = cls.virtuals.get().must().vtable_size();
        for slot in &slots[..size as usize] {
            let slot_fn = slot.function.get().must();
            let overrider = top.and_then(|top| self.declared_overrider(top, slot_fn));
            let mut entry = DraftVal::<'a, VtableEntry>::zeroed();
            if let Some(overrider) = overrider {
                entry.set_value_link_ref(|e| &e.function, Some(overrider.as_ref()));
                entry.set(|e| &e.kind, slot.kind);
                entry.set(|e| &e.overrider, 0);
            } else {
                entry.set_value_link_ref(|e| &e.function, Some(slot_fn));
                entry.set(|e| &e.kind, slot.kind);
                entry.set(|e| &e.overrider, segment);
            }
            crate::compat::cpp_try!(self.group_entries_.push_non_drop(entry));
        }
        Ok(())
    }

    pub(super) fn group_below(
        &self,
        top: Option<&'a ClassEntity>,
        cls: &'a ClassEntity,
        segment: u32,
        within: u32,
    ) -> Result<(), BadAlloc> {
        let grouped = cls.virtuals.get().must().group.get().is_some();
        self.group_chain_.clear();
        let mut parent = segment;
        let mut link = cls;
        loop {
            if grouped {
                crate::compat::cpp_try!(self.group_chain_.set(link.scope.ptr().cast(), parent));
                let mut base = link.bases.get();
                while let Some(edge) = base {
                    crate::compat::cpp_try!(
                        self.group_chain_.set(ptr::from_ref(edge).cast(), parent)
                    );
                    base = edge.next.get();
                }
            }
            let primary = link.virtuals.get().must().primary_base.get();
            let Some(primary) = primary.filter(|p| !p.is_virtual.get()) else {
                break;
            };
            let next = primary.class();
            let own = self.group_segments_.len() as u32;
            let above = self.group_segments_.copy_at(parent as usize).first_entry;
            let first_entry = self.group_entries_.len() as u32;
            let mut seg = DraftVal::<'a, VtableSegment>::zeroed();
            seg.set_value_link_ref(|s| &s.cls, Some(next));
            seg.set_value_link_ref(|s| &s.base, Some(primary));
            seg.set(|s| &s.parent, parent);
            seg.set(|s| &s.first_entry, first_entry);
            seg.set(|s| &s.shared, true);
            seg.set(|s| &s.within, within);
            crate::compat::cpp_try!(self.group_segments_.push_non_drop(seg));
            let slots = crate::compat::cpp_try!(self.virtual_slots_slice(next));
            let size = next.virtuals.get().must().vtable_size();
            for i in 0..size {
                let mut entry = self.group_entries_.copy_at(above.wrapping_add(i) as usize);
                let slot = &slots[i as usize];
                entry.set(|e| &e.kind, slot.kind);
                if entry.overrider == parent {
                    let slot_fn = slot.function.get().must();
                    let overrider = self.declared_overrider(link, slot_fn);
                    let mut updated = DraftVal::<'a, VtableEntry>::zeroed();
                    if let Some(overrider) = overrider {
                        updated.set_value_link_ref(|e| &e.function, Some(overrider.as_ref()));
                        updated.set(|e| &e.kind, slot.kind);
                        updated.set(|e| &e.overrider, parent);
                    } else {
                        updated.set_value_link_ref(|e| &e.function, Some(slot_fn));
                        updated.set(|e| &e.kind, slot.kind);
                        updated.set(|e| &e.overrider, own);
                    }
                    entry = updated;
                }
                crate::compat::cpp_try!(self.group_entries_.push_non_drop(entry));
            }
            link = next;
            parent = own;
        }
        if grouped {
            crate::compat::cpp_try!(self.group_splice(top, cls, within, false));
        }
        Ok(())
    }

    pub(super) fn group_splice(
        &self,
        top: Option<&'a ClassEntity>,
        cls: &'a ClassEntity,
        within: u32,
        chained: bool,
    ) -> Result<(), BadAlloc> {
        let Some(group) = cls.virtuals.get().must().group.get() else {
            return Ok(());
        };
        let first = (self.group_segments_.len() as u32).wrapping_sub(1);
        let segments = group.segments_slice();
        let entries = group.entries_slice();
        let mut j = 1usize;
        while j < segments.len() && segments[j].within == 0 {
            let from = &segments[j];
            let from_cls = from.cls.get().must();
            let parent = if from.parent != 0 {
                first.wrapping_add(from.parent)
            } else if chained {
                0
            } else {
                self.group_chain_.find(from.base.ptr().cast())
            };
            let first_entry = self.group_entries_.len() as u32;
            let mut seg = DraftVal::<'a, VtableSegment>::zeroed();
            seg.set_value_link_ref(|s| &s.cls, Some(from_cls));
            seg.set_value_link_ref(|s| &s.base, from.base.get());
            seg.set(|s| &s.parent, parent);
            seg.set(|s| &s.first_entry, first_entry);
            seg.set(|s| &s.shared, from.shared);
            seg.set(|s| &s.within, within);
            crate::compat::cpp_try!(self.group_segments_.push_non_drop(seg));
            let base_entry = from.first_entry as usize;
            let size = from_cls.virtuals.get().must().vtable_size();
            for i in 0..size {
                let slot = &entries[base_entry + i as usize];
                let slot_fn = slot.function.get().must();
                let overrider = top.and_then(|top| self.declared_overrider(top, slot_fn));
                let mut entry = DraftVal::<'a, VtableEntry>::zeroed();
                if let Some(overrider) = overrider {
                    entry.set_value_link_ref(|e| &e.function, Some(overrider.as_ref()));
                    entry.set(|e| &e.kind, slot.kind);
                    entry.set(|e| &e.overrider, 0);
                } else {
                    entry.set_value_link_ref(|e| &e.function, Some(slot_fn));
                    entry.set(|e| &e.kind, slot.kind);
                    entry.set(
                        |e| &e.overrider,
                        if slot.overrider != 0 {
                            first.wrapping_add(slot.overrider)
                        } else if chained {
                            0
                        } else {
                            self.group_chain_.find(slot_fn.base.owner.ptr().cast())
                        },
                    );
                }
                crate::compat::cpp_try!(self.group_entries_.push_non_drop(entry));
            }
            j += 1;
        }
        Ok(())
    }

    pub(super) fn has_virtual_base(
        &self,
        cls: &ClassEntity,
        base: &ClassEntity,
    ) -> Result<bool, BadAlloc> {
        let cls_ptr = ptr::from_ref(cls);
        if self.virtual_base_indexed_.find(cls_ptr.cast()) == PointerMap::kMissing {
            crate::compat::cpp_try!(self.virtual_base_indexed_.set(cls_ptr.cast(), 1));
            for vb in VirtualBaseView(cls) {
                crate::compat::cpp_try!(self.virtual_base_index_.insert(
                    &VirtualBaseKey {
                        cls: cls_ptr,
                        base: ptr::from_ref(vb.base_record().class()),
                    },
                    &true,
                ));
            }
        }
        Ok(self.virtual_base_index_.contains(&VirtualBaseKey {
            cls: cls_ptr,
            base: ptr::from_ref(base),
        }))
    }

    pub(super) fn chain_overrider(
        &self,
        head: &'a ClassEntity,
        function: &FunctionEntity,
        vbase: &ClassEntity,
    ) -> Result<Option<ArenaNode<'a, FunctionEntity>>, BadAlloc> {
        self.chain_walk_.clear();
        let mut found: Option<ArenaNode<'a, FunctionEntity>> = None;
        let mut link = Some(head);
        let fn_ptr = ptr::from_ref(function);
        let vbase_ptr = ptr::from_ref(vbase);
        while let Some(current) = link {
            let key = ChainKey {
                cls: ptr::from_ref(current),
                function: fn_ptr,
                vbase: vbase_ptr,
            };
            if let Some(known) = self.chain_overriders_.find(&key) {
                found = known;
                break;
            }
            if !ptr::eq(current, head)
                && !crate::compat::cpp_try!(self.has_virtual_base(current, vbase))
            {
                break;
            }
            crate::compat::cpp_try!(self.chain_walk_.push(current));
            found = self.declared_overrider(current, function);
            if found.is_some() {
                break;
            }
            link = NonVirtualPrimary(current);
        }
        for i in 0..self.chain_walk_.len() {
            let current = self.chain_walk_.at(i);
            crate::compat::cpp_try!(self.chain_overriders_.insert(
                &ChainKey {
                    cls: ptr::from_ref(current),
                    function: fn_ptr,
                    vbase: vbase_ptr,
                },
                &found,
            ));
        }
        Ok(found)
    }

    pub(super) fn slot_levels(&self, cls: &'a ClassEntity) -> Result<Option<usize>, BadAlloc> {
        let known = self.slot_level_index_.find(ptr::from_ref(cls).cast());
        if known != PointerMap::kMissing {
            return Ok((known != 0 && self.slot_level_store_.capacity() != 0)
                .then(|| known.wrapping_sub(1) as usize));
        }
        self.slot_level_chain_.clear();
        let mut link = Some(cls);
        while let Some(current) = link
            && self.slot_level_index_.find(ptr::from_ref(current).cast()) == PointerMap::kMissing
        {
            crate::compat::cpp_try!(self.slot_level_chain_.push(current));
            link = current
                .virtuals
                .get()
                .and_then(|v| v.primary_base.get())
                .map(BaseClass::class);
        }
        for c in (0..self.slot_level_chain_.len()).rev() {
            let link = self.slot_level_chain_.at(c);
            let primary = link.virtuals.get().and_then(|v| v.primary_base.get());
            let below = primary.map_or(0, |p| {
                self.slot_level_index_.find(ptr::from_ref(p.class()).cast())
            });
            let virtual_edge = primary.is_some_and(|p| p.is_virtual.get());
            if !virtual_edge && below == 0 {
                crate::compat::cpp_try!(self.slot_level_index_.set(ptr::from_ref(link).cast(), 0));
                continue;
            }
            let size = link.virtuals.get().must().vtable_size();
            let slots = crate::compat::cpp_try!(self.virtual_slots_slice(link));
            let first = self.slot_level_store_.len() as u32;
            let primary_class = primary.map(BaseClass::class);
            let primary_vtable_size = primary_class
                .and_then(|p| p.virtuals.get())
                .map_or(0, VirtualFacts::vtable_size);
            for i in 0..size {
                let slot = &slots[i as usize];
                let base_slot = if slot.kind == SlotKind::DeletingDestructor {
                    i.wrapping_sub(1)
                } else {
                    i
                };
                let function = slot.function.get().must();
                let mut level: Option<&'a ClassEntity> = None;
                if function.base.owner.ptr() != link.scope.ptr()
                    || function.vtable_slot() != base_slot
                {
                    if below != 0 && i < primary_vtable_size {
                        level = self
                            .slot_level_store_
                            .at(below.wrapping_sub(1).wrapping_add(i) as usize);
                    }
                    if level.is_none() && virtual_edge {
                        level = primary_class;
                    }
                }
                crate::compat::cpp_try!(self.slot_level_store_.push(level));
            }
            crate::compat::cpp_try!(
                self.slot_level_index_
                    .set(ptr::from_ref(link).cast(), first.wrapping_add(1))
            );
        }
        let index = self.slot_level_index_.find(ptr::from_ref(cls).cast());
        Ok((index != 0 && self.slot_level_store_.capacity() != 0)
            .then(|| index.wrapping_sub(1) as usize))
    }

    pub(super) fn group_dominates(
        &self,
        over: &mut DraftVal<'a, VtableEntry>,
        under: &mut DraftVal<'a, VtableEntry>,
    ) -> Result<bool, AnalyzerFailure> {
        let derived = ClassOfRef(
            over.as_view()
                .value_link_ref(|e| &e.function)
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
                .must(),
        );
        let base = ClassOfRef(
            under
                .as_view()
                .value_link_ref(|e| &e.function)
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
                .must(),
        );
        let (Some(derived), Some(base)) = (derived, base) else {
            return Ok(false);
        };
        if ptr::eq(derived, base)
            || !crate::compat::cpp_try!(self.conversions().is_base_of(Some(base), Some(derived)))
        {
            return Ok(false);
        }
        let within = self
            .group_segments_
            .copy_at(under.overrider as usize)
            .within;
        if within != 0
            && HasVirtualBase(
                derived,
                self.group_segments_
                    .copy_at(within as usize)
                    .cls
                    .get()
                    .must(),
            )
        {
            return Ok(true);
        }
        if under.overrider == over.overrider {
            return Ok(true);
        }
        let mut segment = under.overrider;
        while segment != 0 {
            let seg = self.group_segments_.copy_at(segment as usize);
            if seg.within == segment {
                break;
            }
            let parent = seg.parent;
            if parent == over.overrider {
                return Ok(parent != 0
                    || crate::compat::cpp_try!(self.group_chain_depth(seg.base.ptr().cast()))
                        >= crate::compat::cpp_try!(
                            self.group_chain_depth(ptr::from_ref(derived).cast())
                        ));
            }
            segment = parent;
        }
        Ok(false)
    }

    pub(super) fn group_chain_depth(&self, key: *const std::ffi::c_void) -> Result<u32, BadAlloc> {
        let head = self.group_segments_.copy_at(0);
        if self.group_depths_.find(head.cls.ptr().cast()) == PointerMap::kMissing {
            let mut depth = 0u32;
            let mut link = head.cls.get();
            while let Some(current) = link {
                crate::compat::cpp_try!(
                    self.group_depths_.set(ptr::from_ref(current).cast(), depth)
                );
                let mut base = current.bases.get();
                while let Some(edge) = base {
                    crate::compat::cpp_try!(
                        self.group_depths_.set(ptr::from_ref(edge).cast(), depth)
                    );
                    base = edge.next.get();
                }
                depth = depth.wrapping_add(1);
                link = NonVirtualPrimary(current);
            }
        }
        Ok(self.group_depths_.find(key))
    }

    pub(super) fn group_outside(&self, location: u32) -> Result<(), AnalyzerFailure> {
        self.group_shared_.clear();
        self.group_depths_.clear();
        let mut count = 0u32;
        for s in 1..self.group_segments_.len() {
            let segment = self.group_segments_.copy_at(s);
            if segment.within == s as u32 {
                crate::compat::cpp_try!(self.group_shared_.set(segment.cls.ptr().cast(), count));
                count = count.wrapping_add(1);
            }
        }
        if count == 0 {
            return Ok(());
        }
        self.group_subobjects_.clear();
        let head = self
            .group_segments_
            .copy_at(0)
            .as_view()
            .value_link_ref(|s| &s.cls)
            .must();
        if !VirtualBaseView(head).is_empty() {
            crate::compat::cpp_try!(self.group_subobjects_.push(GroupSubobject {
                cls: head,
                segment: 0,
                within: 0,
            }));
        }
        for s in 1..self.group_segments_.len() {
            let mut part = self.group_segments_.copy_at(s);
            let part_cls = part.as_view().value_link_ref(|p| &p.cls).must();
            if !VirtualBaseView(part_cls).is_empty() {
                crate::compat::cpp_try!(self.group_subobjects_.push(GroupSubobject {
                    cls: part_cls,
                    segment: s as u32,
                    within: part.within,
                }));
            }
        }
        crate::compat::cpp_try!(self.group_starts_.assign(count.wrapping_add(1) as usize, 0));
        for m in 0..self.group_subobjects_.len() {
            let subobject = self.group_subobjects_.at(m);
            for vb in VirtualBaseView(subobject.cls) {
                let k = self
                    .group_shared_
                    .find(ptr::from_ref(vb.base_record().class()).cast());
                if k != PointerMap::kMissing {
                    let at = k.wrapping_add(1) as usize;
                    self.group_starts_
                        .set_at(at, self.group_starts_.at(at).wrapping_add(1));
                }
            }
        }
        for k in 0..count {
            let next = k.wrapping_add(1) as usize;
            self.group_starts_.set_at(
                next,
                self.group_starts_
                    .at(next)
                    .wrapping_add(self.group_starts_.at(k as usize)),
            );
        }
        let size = self.group_starts_.at(count as usize) as usize;
        crate::compat::cpp_try!(self.group_members_.resize(size, 0));
        for m in 0..self.group_subobjects_.len() {
            let cls = self.group_subobjects_.at(m).cls;
            for vb in VirtualBaseView(cls) {
                let k = self
                    .group_shared_
                    .find(ptr::from_ref(vb.base_record().class()).cast());
                if k != PointerMap::kMissing {
                    let position = self.group_starts_.at(k as usize);
                    self.group_starts_
                        .set_at(k as usize, position.wrapping_add(1));
                    self.group_members_.set_at(position as usize, m as u32);
                }
            }
        }
        for k in (1..=count).rev() {
            self.group_starts_.set_at(
                k as usize,
                self.group_starts_.at(k.wrapping_sub(1) as usize),
            );
        }
        self.group_starts_.set_at(0, 0);
        for s in 1..self.group_segments_.len() {
            let segment = self.group_segments_.copy_at(s);
            if segment.within == 0 {
                continue;
            }
            let vbase_seg = self.group_segments_.copy_at(segment.within as usize);
            let vbase = vbase_seg.cls.get().must();
            let k = self.group_shared_.find(ptr::from_ref(vbase).cast());
            let size = segment.cls.get().must().virtuals.get().must().vtable_size();
            let mut i = 0;
            while i < size
                && self.group_starts_.at(k as usize)
                    != self.group_starts_.at(k.wrapping_add(1) as usize)
            {
                let at = segment.first_entry.wrapping_add(i) as usize;
                let entry = self.group_entries_.copy_at(at);
                let entry_fn = entry.function.get().must();
                let mut chosen: Option<usize> = None;
                let mut found = 0u32;
                self.group_candidates_.clear_drafts();
                let mut m = self.group_starts_.at(k as usize);
                while m < self.group_starts_.at(k.wrapping_add(1) as usize) {
                    let subobject = self
                        .group_subobjects_
                        .at(self.group_members_.at(m as usize) as usize);
                    if subobject.within != segment.within {
                        let overrider = if subobject.segment == 0 {
                            crate::compat::cpp_try!(self.chain_overrider(
                                subobject.cls,
                                entry_fn,
                                vbase,
                            ))
                        } else {
                            self.declared_overrider(subobject.cls, entry_fn)
                        };
                        if let Some(overrider) = overrider {
                            let mut cand = DraftVal::<'a, VtableEntry>::zeroed();
                            cand.set_value_link_ref(|e| &e.function, Some(overrider.as_ref()));
                            cand.set(|e| &e.kind, entry.kind);
                            cand.set(|e| &e.overrider, subobject.segment);
                            crate::compat::cpp_try!(self.group_candidates_.push_non_drop(cand));
                        }
                    }
                    m = m.wrapping_add(1);
                }
                for c in 0..self.group_candidates_.len() {
                    let mut candidate = self.group_candidates_.copy_at(c);
                    let mut dominated = false;
                    for o in 0..self.group_candidates_.len() {
                        let mut other = self.group_candidates_.copy_at(o);
                        dominated = dominated
                            || crate::compat::cpp_try!(
                                self.group_dominates(&mut other, &mut candidate)
                            );
                    }
                    if dominated
                        || chosen.is_some_and(|p| {
                            let previous = self.group_candidates_.copy_at(p);
                            previous.function.ptr() == candidate.function.ptr()
                                && previous.overrider == candidate.overrider
                        })
                    {
                        continue;
                    }
                    chosen = Some(c);
                    found = found.wrapping_add(1);
                }
                if found > 1 {
                    return Err(self.error(
                        location,
                        Message::new(c"a virtual function has no unique final overrider"),
                    ));
                }
                if let Some(c) = chosen {
                    self.group_entries_
                        .set_draft_at(at, self.group_candidates_.copy_at(c));
                }
                i += 1;
            }
        }
        Ok(())
    }

    pub(super) fn share_virtual_primaries(
        &self,
        entity: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let mut is_virtual = false;
        crate::compat::cpp_try!(self.itanium_primary(entity, &mut is_virtual));
        let mut any = is_virtual;
        let mut s = 1;
        while s < self.group_segments_.len() && !any {
            let mut part = self.group_segments_.copy_at(s);
            if part.within == s as u32 {
                let part_cls = part.as_view().value_link_ref(|p| &p.cls).must();
                crate::compat::cpp_try!(self.itanium_primary(part_cls, &mut is_virtual));
            }
            any = any || (part.within == s as u32 && is_virtual);
            s += 1;
        }
        any = any || crate::compat::cpp_try!(self.has_indirect_primaries(entity));
        let mut size = 0;
        let mut alignment = 0;
        if !any
            || !crate::compat::cpp_try!(self.type_size(
                entity.base.r#type.get().must(),
                &mut size,
                &mut alignment,
                location,
            ))
        {
            return Ok(());
        }
        let count = self.group_segments_.len();
        crate::compat::cpp_try!(self.share_offsets_.assign(count, 0u64));
        for s in 1..count {
            let part = self.group_segments_.copy_at(s);
            let above = if part.within == s as u32 {
                0u64
            } else {
                self.share_offsets_.at(part.parent as usize)
            };
            self.share_offsets_
                .set_at(s, above.wrapping_add(part.base.get().must().offset.get()));
        }
        self.share_heads_.clear();
        crate::compat::cpp_try!(self.share_next_.assign(count, PointerMap::kMissing));
        for k in (1..count).rev() {
            let part = self.group_segments_.copy_at(k);
            let primary = part
                .cls
                .get()
                .must()
                .virtuals
                .get()
                .must()
                .primary_base
                .get();
            let Some(primary) = primary.filter(|p| p.is_virtual.get()) else {
                continue;
            };
            let base_key = primary.base.ptr().cast();
            self.share_next_.set_at(k, self.share_heads_.find(base_key));
            crate::compat::cpp_try!(self.share_heads_.set(base_key, k as u32));
        }
        self.share_chain_.clear();
        let mut link = Some(entity);
        while let Some(current) = link {
            let primary = current.virtuals.get().must().primary_base.get();
            if let Some(primary) = primary
                && primary.is_virtual.get()
            {
                crate::compat::cpp_try!(self.share_chain_.set(primary.base.ptr().cast(), 1));
            }
            link = NonVirtualPrimary(current);
        }
        for s in 1..count {
            let part = self.group_segments_.copy_at(s);
            if part.within != s as u32 {
                continue;
            }
            let shared = part.cls.ptr();
            let mut parent = PointerMap::kMissing;
            let mut k = self.share_heads_.find(shared.cast());
            while k != PointerMap::kMissing && parent == PointerMap::kMissing {
                if k != s as u32 && self.share_offsets_.at(k as usize) == self.share_offsets_.at(s)
                {
                    parent = k;
                }
                k = self.share_next_.at(k as usize);
            }
            if parent == PointerMap::kMissing
                && self.share_offsets_.at(s) == 0
                && self.share_chain_.find(shared.cast()) != PointerMap::kMissing
            {
                parent = 0;
            }
            if parent == PointerMap::kMissing {
                continue;
            }
            self.group_segments_.update_draft_at(s, |seg| {
                seg.set(|x| &x.shared, true);
                seg.set(|x| &x.parent, parent);
            });
        }
        self.share_levels_.clear();
        for s in 1..count {
            let part = self.group_segments_.copy_at(s);
            if part.within == s as u32 {
                crate::compat::cpp_try!(self.share_levels_.set(part.cls.ptr().cast(), s as u32));
            }
        }
        for s in 0..count {
            let cls = self
                .group_segments_
                .copy_at(s)
                .as_view()
                .value_link_ref(|p| &p.cls)
                .must();
            let slot_level = crate::compat::cpp_try!(self.slot_levels(cls));
            if let Some(base_idx) = slot_level {
                let size = cls.virtuals.get().must().vtable_size();
                for i in 0..size {
                    let identity = self.slot_level_store_.at(base_idx + i as usize);
                    let level = identity.map_or(PointerMap::kMissing, |id| {
                        self.share_levels_.find(ptr::from_ref(id).cast())
                    });
                    if level != PointerMap::kMissing && level != s as u32 {
                        let target =
                            self.group_segments_.copy_at(s).first_entry.wrapping_add(i) as usize;
                        let from = self
                            .group_segments_
                            .copy_at(level as usize)
                            .first_entry
                            .wrapping_add(i) as usize;
                        self.group_entries_
                            .set_draft_at(target, self.group_entries_.copy_at(from));
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn push_override_bases(
        &self,
        entity: &'a ClassEntity,
        primary: Option<&'a BaseClass>,
        virtual_primary: Option<&'a ClassEntity>,
    ) -> Result<(), BadAlloc> {
        let mark = self.override_stack_.len();
        let mut met = false;
        let primary_ptr = primary.map_or(ptr::null(), ptr::from_ref);
        let virtual_primary_ptr = virtual_primary.map_or(ptr::null(), ptr::from_ref);
        let mut base = entity.bases.get();
        while let Some(edge) = base {
            let edge_cls = edge.class();
            let on_path = ptr::from_ref(edge) == primary_ptr
                || (edge.is_virtual.get() && ptr::from_ref(edge_cls) == virtual_primary_ptr);
            met = met || on_path;
            crate::compat::cpp_try!(self.override_stack_.push(OverrideStep {
                entity: edge_cls,
                primary: on_path,
            }));
            base = edge.next.get();
        }
        self.override_stack_.reverse_tail(mark);
        if let Some(virtual_primary) = virtual_primary
            && !met
        {
            crate::compat::cpp_try!(self.override_stack_.push(OverrideStep {
                entity: virtual_primary,
                primary: true,
            }));
        }
        Ok(())
    }

    pub(super) fn check_override_result(
        &self,
        function: &'a FunctionEntity,
        overridden: &'a FunctionEntity,
        cls: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let mine = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let theirs = overridden
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if ptr::eq(mine, theirs) {
            return Ok(());
        }
        let shaped = mine.kind == theirs.kind
            && mine.cv == theirs.cv
            && (mine.kind == TypeKind::Pointer
                || mine.kind == TypeKind::LValueReference
                || mine.kind == TypeKind::RValueReference);
        let derived = if shaped {
            ClassOfRef(mine.element_type().must())
        } else {
            None
        };
        let base = if shaped {
            ClassOfRef(theirs.element_type().must())
        } else {
            None
        };
        let (Some(derived), Some(base)) = (derived, base) else {
            return Err(self.error(
                location,
                Message::new(
                    c"an overrider's return type is neither the overridden function's nor covariant with it",
                ),
            ));
        };
        if mine.element_type().must().cv & !theirs.element_type().must().cv != 0 {
            return Err(self.error(
                location,
                Message::new(
                    c"a covariant return type more cv-qualified than the overridden function's",
                ),
            ));
        }
        if ptr::eq(derived, base) {
            return Ok(());
        }
        if !ptr::eq(derived, cls) && !crate::compat::cpp_try!(self.require_complete(Some(derived)))
        {
            return Err(self.error(
                location,
                Message::new(c"a covariant return type of an incomplete class"),
            ));
        }
        if !crate::compat::cpp_try!(self.conversions().is_base_of(Some(base), Some(derived))) {
            return Err(self.error(
                location,
                Message::new(
                    c"a covariant return type whose class is not derived from the overridden function's",
                ),
            ));
        }
        if crate::compat::cpp_try!(self.base_path_facts(base, derived, location))
            & Self::kBasePathCount
            > 1
        {
            return Err(self.error(
                location,
                Message::new(
                    c"a covariant return type whose class has the overridden function's as an ambiguous base",
                ),
            ));
        }
        self.check_base_access(Some(derived), Some(base), cls.scope.get(), location)
    }

    pub(super) fn result_needs_adjustment(
        &self,
        function: &'a FunctionEntity,
        overridden: &'a FunctionEntity,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mine = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        let theirs = overridden
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type()
            .must();
        if ptr::eq(mine, theirs) || !(mine.kind == TypeKind::Pointer || mine.is_reference()) {
            return Ok(false);
        }
        let derived = ClassOfRef(mine.element_type().must());
        let base = ClassOfRef(theirs.element_type().must());
        let (Some(derived), Some(base)) = (derived, base) else {
            return Ok(false);
        };
        if ptr::eq(derived, base) {
            return Ok(false);
        }
        let mut size = 0;
        let mut alignment = 0;
        let mut offset = 0;
        if !crate::compat::cpp_try!(self.type_size(
            derived.base.r#type.get().must(),
            &mut size,
            &mut alignment,
            location,
        )) {
            return Ok(false);
        }
        Ok(!NonVirtualBaseOffset(derived, base, &mut offset) || offset != 0)
    }

    pub(super) fn pure_specifier(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        initializer: Option<RefNode<'a, Initializer>>,
        member: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        if initializer.is_none_or(|init| init.kind != InitializerKind::Assign) {
            return Ok(());
        }
        if !IsPureSpecifier(initializer) || !function.is_virtual.get() || !member {
            return Err(self.error(
                location,
                Message::new(
                    c"a pure-specifier on a declaration that is not of a virtual function",
                ),
            ));
        }
        function.pure.set(true);
        Ok(())
    }

    #[inline(never)]
    pub(super) fn virtual_definition(
        &self,
        function: &'a FunctionEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let cls = if function.member.get() {
            function
                .base
                .owner
                .get()
                .and_then(|owner| owner.entity.get())
                .and_then(|entity| entity.r#type.get())
                .and_then(ClassOfRef)
        } else {
            None
        };
        if let Some(cls) = cls
            && let Some(facts) = cls.virtuals.get()
            && function.destructor.get()
            && function.is_virtual.get()
            && !function.deleted.get()
            && facts.deleting_deallocator.is_null()
        {
            let deallocator =
                crate::compat::cpp_try!(self.virtual_deallocation(cls, true, location));
            self.arena_
                .own_ref(facts)
                .set_link_ref(|f| &f.deleting_deallocator, deallocator);
        }
        Ok(())
    }

    pub(super) fn virtual_deallocation(
        &self,
        entity: &'a ClassEntity,
        fatal: bool,
        location: u32,
    ) -> Result<Option<&'a FunctionEntity>, AnalyzerFailure> {
        let key = crate::compat::cpp_try!(self.operator_key(TokenKind::KW_DELETE)).must();
        let mut found = crate::compat::cpp_try!(self.names_.qualified(
            entity.scope.get().must(),
            key,
            LookupFilter::Ordinary,
        ));
        let naming = if found.found() { Some(entity) } else { None };
        if !found.found() {
            found = crate::compat::cpp_try!(self.names_.qualified(
                self.graph_.global.get().must(),
                key,
                LookupFilter::Ordinary,
            ));
        }
        let functions = found.functions.map(ArenaNode::as_ref);
        let function = if found
            .binding
            .is_some_and(|binding| binding.kind == BindingKind::Function)
            && found.functions.is_some()
        {
            crate::compat::cpp_try!(
                self.usual_deallocation(found.functions, Some(entity.base.r#type.get().must()),)
            )
            .map(ArenaNode::as_ref)
        } else {
            None
        };
        if !fatal {
            let Some(func) = function else {
                return Ok(None);
            };
            if func.deleted.get() {
                return Ok(None);
            }
            if let Some(naming) = naming {
                let mut node = functions;
                while let Some(current) = node {
                    let binding = current.binding.get().must();
                    if binding.entity.ptr().cast_const() == ptr::from_ref(func).cast()
                        && let Some(declared_in) = binding.declared_in.get()
                        && declared_in.kind == ScopeKind::Class
                    {
                        let declaring = declared_in.entity.get_as::<ClassEntity>().must();
                        let mut via = None;
                        if !crate::compat::cpp_try!(Self::accessible(
                            self,
                            (naming, declaring, binding.access.get()),
                            entity.scope.get(),
                            Some(&mut via),
                            location,
                            None,
                        )) {
                            return Ok(None);
                        }
                    }
                    node = current.next.get();
                }
            }
            return Ok(Some(func));
        }
        if !found
            .binding
            .is_some_and(|binding| binding.kind == BindingKind::Function)
        {
            return Err(self.error(
                location,
                Message::new(c"no deallocation function for a virtual destructor"),
            ));
        }
        let Some(func) = function else {
            return Err(self.error(
                location,
                Message::new(c"no usual deallocation function for a virtual destructor"),
            ));
        };
        crate::compat::cpp_try!(self.check_not_deleted(func, location));
        crate::compat::cpp_try!(Self::check_function_access(
            self,
            Some(func),
            functions,
            naming,
            None,
            entity.scope.get(),
            location,
        ));
        Ok(Some(func))
    }

    #[inline(never)]
    pub(super) fn virtual_declaration(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        specifiers: &Specifiers<'a>,
        info: &DeclaratorInfo<'a>,
        first: bool,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let (mut is_override, mut is_final) = (false, false);
        if let Some(virt_suffix) = info.virt_suffix {
            let final_key = self.final_key_.get().map_or(ptr::null(), ptr::from_ref);
            for qualifier in virt_suffix.get().qualifiers.iter() {
                if qualifier.kind != FunctionQualifierKind::Virt {
                    continue;
                }
                let seen = if qualifier.virt.ptr() == final_key {
                    &mut is_final
                } else {
                    &mut is_override
                };
                if *seen {
                    return Err(self.error(
                        qualifier.location,
                        Message::new(c"a repeated virt-specifier"),
                    ));
                }
                *seen = true;
            }
        }
        let function_ref = function.as_ref();
        if !first || !function_ref.member.get() || specifiers.is_friend {
            if specifiers.is_virtual {
                return Err(self.error(
                    location,
                    Message::new(
                        c"virtual outside the initial declaration of a class member function",
                    ),
                ));
            }
            if is_override || is_final {
                return Err(self.error(
                    location,
                    Message::new(
                        c"a virt-specifier outside the declaration of a class member function",
                    ),
                ));
            }
            return Ok(());
        }
        let cls = function
            .get_same_link(|f| &f.base.owner)
            .must()
            .get_same_link(|s| &s.entity)
            .must()
            .cast::<ClassEntity>();
        if specifiers.is_virtual && function_ref.is_static.get() {
            return Err(self.error(
                location,
                Message::new(c"a static member function declared virtual"),
            ));
        }
        if specifiers.is_virtual && function_ref.constructor.get() {
            return Err(self.error(location, Message::new(c"a constructor declared virtual")));
        }
        if specifiers.is_virtual && cls.key.get() == TokenKind::KW_UNION {
            return Err(self.error(location, Message::new(c"a union with a virtual function")));
        }
        function_ref.is_override.set(is_override);
        function_ref.is_final.set(is_final);
        crate::compat::cpp_try!(self.override_facts(function, cls, location));
        if is_override
            && function_ref.overridden.is_null()
            && !function_ref.overrides_other_base.get()
        {
            return Err(self.error(
                location,
                Message::new(c"a function marked override overrides no base class member function"),
            ));
        }
        if is_final && !function_ref.is_virtual.get() {
            return Err(self.error(
                location,
                Message::new(c"a function marked final is not virtual"),
            ));
        }
        if function_ref.is_virtual.get()
            && function_ref.is_constexpr.get()
            && (!self.cxx20_.get() || function_ref.is_consteval().get())
        {
            return Err(self.error(location, Message::new(c"a constexpr virtual function")));
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn override_facts(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        cls: ArenaNode<'a, ClassEntity>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        let cls_ref = cls.as_ref();
        if function_ref.constructor.get() || function_ref.templated.get() {
            return Ok(());
        }
        if function_ref.destructor.get()
            || (self
                .virtual_names_
                .find(function_ref.base.name.ptr().cast())
                != PointerMap::kMissing
                && self
                    .virtual_signatures_
                    .find(function_ref.signature.ptr().cast())
                    != PointerMap::kMissing)
        {
            self.override_stack_.clear();
            self.override_visits_.clear();
            let mut primary_virtual = false;
            let primary =
                crate::compat::cpp_try!(self.itanium_primary(cls_ref, &mut primary_virtual));
            let mut direct: Option<&'a BaseClass> = None;
            let mut base = cls_ref.bases.get();
            while let Some(edge) = base
                && direct.is_none()
            {
                if !edge.is_virtual.get() && edge.class().dynamic.get() {
                    direct = Some(edge);
                }
                base = edge.next.get();
            }
            crate::compat::cpp_try!(self.push_override_bases(
                cls_ref,
                direct,
                if primary_virtual { primary } else { None },
            ));
            while let Some(step) = self.override_stack_.pop() {
                let candidate = step.entity;
                let visit = if step.primary { 2 } else { 1 };
                let visited = self.override_visits_.find(ptr::from_ref(candidate).cast());
                if !candidate.polymorphic.get()
                    || (visited != PointerMap::kMissing && visited >= visit)
                {
                    continue;
                }
                crate::compat::cpp_try!(
                    self.override_visits_
                        .set(ptr::from_ref(candidate).cast(), visit)
                );
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.graph_
                        .override_steps
                        .set(self.graph_.override_steps.get().wrapping_add(1));
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.graph_
                        .override_steps
                        .update(|mut counter| *counter.pre_increment());
                }
                let node = if function_ref.destructor.get() {
                    None
                } else {
                    self.names_.overload(
                        candidate.scope.get().must(),
                        function_ref.base.name.borrow().must(),
                        function_ref.signature.ptr(),
                        ptr::null(),
                    )
                };
                let found = if function_ref.destructor.get() {
                    candidate.destructor.get()
                } else if let Some(node) = node {
                    node.as_ref()
                        .binding
                        .get()
                        .must()
                        .entity
                        .get_as::<FunctionEntity>()
                } else {
                    None
                };
                let Some(found) = found
                    .filter(|f| f.base.owner.ptr() == candidate.scope.ptr() && !f.templated.get())
                else {
                    let primary = if step.primary {
                        candidate.virtuals.get().and_then(|v| v.primary_base.get())
                    } else {
                        None
                    };
                    crate::compat::cpp_try!(self.push_override_bases(
                        candidate,
                        primary.filter(|p| !p.is_virtual.get()),
                        primary.filter(|p| p.is_virtual.get()).map(BaseClass::class),
                    ));
                    continue;
                };
                if found.is_virtual.get() {
                    crate::compat::cpp_try!(self.overrides(
                        function,
                        found,
                        step.primary,
                        cls_ref,
                        location,
                    ));
                }
            }
        }
        if function_ref.is_virtual.get() {
            cls_ref.polymorphic.set(true);
            crate::compat::cpp_try!(
                self.virtual_names_
                    .set(function_ref.base.name.ptr().cast(), 1)
            );
            crate::compat::cpp_try!(
                self.virtual_signatures_
                    .set(function_ref.signature.ptr().cast(), 1)
            );
        }
        Ok(())
    }

    pub(super) fn overrides(
        &self,
        function: ArenaNode<'a, FunctionEntity>,
        found: &'a FunctionEntity,
        primary: bool,
        cls: &'a ClassEntity,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let function_ref = function.as_ref();
        if function_ref.is_static.get() {
            return Err(self.error(
                location,
                Message::new(c"a static member function overrides a virtual function"),
            ));
        }
        if found.is_final.get() {
            return Err(self.error(
                location,
                Message::new(c"overriding a final virtual function"),
            ));
        }
        if found.deleted.get() != function_ref.deleted.get() && !function_ref.destructor.get() {
            return Err(self.error(
                location,
                Message::new(c"a deleted function and a function not deleted override one another"),
            ));
        }
        if !function_ref.destructor.get() {
            crate::compat::cpp_try!(self.check_override_result(function_ref, found, cls, location));
        }
        if (function_ref.exception_spec.get() || !function_ref.destructor.get())
            && crate::compat::cpp_try!(self.function_nothrow(found))
        {
            if function_ref.noexcept_pending.get() {
                crate::compat::cpp_try!(self.pending_overrides_.push(PendingOverride {
                    function: function_ref,
                    location,
                }));
            } else if !function_ref.nothrow.get() {
                return Err(self.error(
                    location,
                    Message::new(
                        c"an overrider allows exceptions its overridden function does not",
                    ),
                ));
            }
        }
        crate::compat::cpp_try!(self.note_exception_override(function_ref, found, location));
        function_ref.is_virtual.set(true);
        found.has_overrider().set(true);
        if primary && function_ref.overridden.is_null() {
            function.set_link_ref(|f| &f.overridden, Some(found));
            function_ref.set_vtable_slot(found.vtable_slot());
        } else if !primary {
            function_ref.overrides_other_base.set(true);
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn virtual_facts(
        &self,
        entity: ArenaNode<'a, ClassEntity>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let entity_ref = entity.as_ref();
        if !entity_ref.dynamic.get() {
            return Ok(());
        }
        let facts_node = if let Some(existing) = entity.get_same_link(|c| &c.virtuals) {
            existing
        } else {
            let facts_node =
                crate::compat::cpp_try!(VirtualFacts::alloc_in(self.arena_, ArenaSlice::empty()));
            entity.set_same_link(|c| &c.virtuals, Some(facts_node));
            facts_node
        };
        let facts = facts_node.as_ref();
        let primary_base = crate::compat::cpp_try!(self.layout_primary(entity_ref));
        facts_node.set_link_ref(|f| &f.primary_base, primary_base);
        let inherited = facts
            .primary_base
            .get()
            .and_then(|base| base.class().virtuals.get());
        facts
            .secondary_bases
            .set(inherited.is_some_and(|i| i.secondary_bases.get()));
        let mut base = entity_ref.bases.get();
        while let Some(edge) = base {
            facts.secondary_bases.set(
                facts.secondary_bases.get()
                    || (ptr::from_ref(edge) != facts.primary_base.ptr().cast_const()
                        && !edge.is_virtual.get()
                        && edge.class().dynamic.get()),
            );
            base = edge.next.get();
        }
        let mut next = inherited.map_or(0, VirtualFacts::vtable_size);
        let mut pure = inherited.map_or(0, VirtualFacts::pure_count);
        let mut key: Option<&'a FunctionEntity> = None;
        let destructor = entity_ref.destructor.get();
        let mut binding = entity_ref.scope.get().must().bindings.get();
        while let Some(b) = binding {
            if b.kind != BindingKind::Function
                || b.entity.get().must().owner.ptr() != entity_ref.scope.ptr()
            {
                binding = b.next.get();
                continue;
            }
            let function = b.entity.get_as::<FunctionEntity>().must();
            if !function.is_virtual.get() || (function.destructor.get() && function.implicit.get())
            {
                binding = b.next.get();
                continue;
            }
            let overridden = function.overridden.get();
            if overridden.is_none()
                || (!function.destructor.get()
                    && crate::compat::cpp_try!(self.result_needs_adjustment(
                        function,
                        overridden.must(),
                        location,
                    )))
            {
                function.set_vtable_slot(next);
                next = next.wrapping_add(if function.destructor.get() { 2 } else { 1 });
            }
            pure = pure.wrapping_add(
                u32::from(function.pure.get())
                    .wrapping_sub(u32::from(overridden.is_some_and(|o| o.pure.get()))),
            );
            if key.is_none()
                && !function.pure.get()
                && !function.is_inline.get()
                && !function.defaulted.get()
                && !function.deleted.get()
            {
                key = Some(function);
            }
            binding = b.next.get();
        }
        for member in [
            destructor,
            entity_ref.copy_assignment.get(),
            entity_ref.move_assignment.get(),
        ] {
            let Some(member) = member else {
                continue;
            };
            if !member.implicit.get() || !member.is_virtual.get() {
                continue;
            }
            if let Some(overridden) = member.overridden.get() {
                pure = pure.wrapping_sub(u32::from(overridden.pure.get()));
            } else {
                member.set_vtable_slot(next);
                next = next.wrapping_add(if member.destructor.get() { 2 } else { 1 });
            }
        }
        if let Some(dtor) = destructor
            && let Some(overridden) = dtor.overridden.get()
            && !dtor.noexcept_pending.get()
            && crate::compat::cpp_try!(self.function_nothrow(overridden))
            && !dtor.nothrow.get()
        {
            return Err(self.error(
                location,
                Message::new(
                    c"a destructor allows exceptions the destructor it overrides does not",
                ),
            ));
        }
        facts.set_vtable_size(next);
        facts.set_pure_count(pure);
        facts_node.set_link_ref(
            |f| &f.key_function,
            if Self::instance_class(entity_ref.scope.get()) {
                None
            } else {
                key
            },
        );
        if let Some(dtor) = destructor
            && dtor.is_virtual.get()
            && !dtor.deleted.get()
        {
            if dtor.implicit.get() || dtor.defaulted.get() {
                let deallocator =
                    crate::compat::cpp_try!(self.virtual_deallocation(entity_ref, false, location));
                facts_node.set_link_ref(|f| &f.deleting_deallocator, deallocator);
                dtor.deleted.set(facts.deleting_deallocator.is_null());
            } else if dtor.defined.get() {
                let deallocator =
                    crate::compat::cpp_try!(self.virtual_deallocation(entity_ref, true, location));
                facts_node.set_link_ref(|f| &f.deleting_deallocator, deallocator);
            }
        }
        if let Some(dtor) = destructor
            && let Some(overridden) = dtor.overridden.get()
            && overridden.deleted.get() != dtor.deleted.get()
        {
            return Err(self.error(
                location,
                Message::new(
                    c"a deleted destructor and a destructor not deleted override one another",
                ),
            ));
        }
        if facts.secondary_bases.get() || !VirtualBaseView(entity_ref).is_empty() {
            crate::compat::cpp_try!(self.vtable_group(entity, location));
            crate::compat::cpp_try!(self.grouped_classes_.push(entity_ref));
        }
        Ok(())
    }
}
