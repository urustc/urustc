//! Translation of dev/src/syntax/name_scopes.cpp.
#![forbid(unsafe_code)]

use super::super::pointer_map_h::PointerMap;
use super::*;
use crate::compat::{BadAlloc, heap, vector};
use std::mem;

const kEmptyKey: u64 = u64::MAX;

fn NameBit(name: &Identifier) -> u64 {
    1u64 << (name.hash() >> 26)
}
#[inline(always)]
fn EdgeDepth(edge: EdgeRef<'_>) -> u32 {
    edge.at.map_or(0, |at| at.depth.get())
}
fn Shallower(a: EdgeRef<'_>, b: EdgeRef<'_>) -> bool {
    EdgeDepth(a) < EdgeDepth(b)
}
const kInitialSlots: usize = 1024;
const kDeclared: u8 = 1;
const kMember: u8 = 2;
const kMemo: u8 = 4;
const kTemplate: u8 = 8;
const kBasedSpecialization: u8 = 16;
const kMemberConflicts: u8 = 32;
const kCompareMembers: u8 = 64;
const kNamespaceTemplateValue: u8 = 128;
fn Found(binding: NameBinding<'_>, prefix_only: bool, namespace_only: bool) -> bool {
    if namespace_only {
        return binding.category == NameCategory::Namespace;
    }
    if binding.category == NameCategory::None {
        return false;
    }
    if !prefix_only {
        return true;
    }
    binding.category == NameCategory::Type
        || binding.category == NameCategory::TypeTemplate
        || binding.category == NameCategory::Namespace
        || binding.scope.is_some()
}
fn IsTypeCategory(category: NameCategory) -> bool {
    category == NameCategory::Type || category == NameCategory::TypeTemplate
}
fn Merge<'a>(previous: NameBinding<'a>, binding: NameBinding<'a>) -> NameBinding<'a> {
    if previous.category == NameCategory::None {
        return binding;
    }
    if previous.category == NameCategory::FunctionTemplate
        && binding.category == NameCategory::Value
    {
        return previous;
    }
    if binding.category == NameCategory::Value && IsTypeCategory(previous.category) {
        return NameBinding::with_category(
            NameCategory::Value,
            false,
            previous.scope,
            false,
            false,
        );
    }
    if previous.category == NameCategory::Value
        && IsTypeCategory(binding.category)
        && binding.scope.is_some()
    {
        return NameBinding::with_category(NameCategory::Value, false, binding.scope, false, false);
    }
    if binding.category == previous.category && binding.scope.is_none() {
        let mut merged = previous;
        merged.flags &= binding.flags | !NameBinding::kTag;
        return merged;
    }
    let mut merged = binding;
    if binding.flags & NameBinding::kTag != 0
        && previous.category == NameCategory::Type
        && previous.flags & NameBinding::kTag == 0
    {
        merged.flags &= !NameBinding::kTag;
    }
    merged
}
impl<'a> NameScopes<'a> {
    /// `arena` is the syntax arena (reservations only) and `scope_arena`
    /// the arena that holds the scope and edge records; the caller never
    /// rewinds the latter while `'a` lasts (see the type).
    #[inline(never)]
    pub fn new(arena: Reservations<'a>, scope_arena: ArenaRef<'a>) -> Result<Self, BadAlloc> {
        let mut slots = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut slots,
            kInitialSlots,
            Slot {
                key: kEmptyKey,
                binding: NameBinding::with_category(NameCategory::None, false, None, false, false),
            },
        ));
        let global_scope = Scope {
            kind_tag: ExtTag::new_base(ScopeKind::Namespace.0),
            memo: Cell::new(false),
            specialization: Cell::new(false),
            uncertain_bases: Cell::new(false),
            parameter_dependent_bases: Cell::new(false),
            parameter_bases: Cell::new(0),
            fixed_bases: Cell::new(0),
            id: 0,
            specialization_visit: Cell::new(0),
            name_bits: Cell::new(0),
            parent: Cell::new(None),
            name: None,
            edges: Cell::new(None),
            member_of: Cell::new(None),
            visit: Cell::new(0),
            depth: Cell::new(0),
        };
        crate::compat::cpp_try!(Self::reserve::<Scope<'a>>(arena));
        let global = crate::compat::cpp_try!(scope_arena.alloc_arena_node(global_scope));
        Ok(Self {
            arena_: arena,
            scope_arena_: scope_arena,
            slots_: slots,
            slot_mask_: kInitialSlots as u32 - 1,
            log_: Vec::new(),
            count_: 0,
            next_scope_id_: 1,
            next_visit_: 0,
            logging_: 0,
            global_: global,
            current_: Some(global),
            #[cfg(not(feature = "telemetry-off"))]
            lookups_: 0,
            #[cfg(feature = "telemetry-off")]
            lookups_: Counter::from_value(0),
            c_source_: false,
            environment_: 0,
            epoch_: 0,
            pending_: Vec::new(),
            marks_: Vec::new(),
            memo_: Vec::new(),
            memo_count_: 0,
            name_epochs_: Vec::new(),
            edge_epoch_: 0,
            categories_: FlatMap::new(),
            conflicts_: 0,
            any_member_conflicts_: false,
            uncertain_: false,
        })
    }
    #[inline(always)]
    fn key_of(scope: &Scope<'_>, name: &Identifier) -> u64 {
        ((scope.id as u64) << 32) | name.id() as u64
    }
    #[inline(always)]
    fn find_slot_mut_in<'s>(slots: &'s mut [Slot<'a>], key: u64) -> &'s mut Slot<'a> {
        let mask = slots.len().checked_sub(1).expect("non-empty slot table");
        let mut index = ((key.wrapping_mul(0x9E3779B97F4A7C15) >> 40) as usize) & mask;
        loop {
            let slot_key = slots[index].key;
            if slot_key == key || slot_key == kEmptyKey {
                return &mut slots[index];
            }
            index = index.wrapping_add(1) & mask;
        }
    }
    #[inline(always)]
    fn find_slot_mut(&mut self, key: u64) -> &mut Slot<'a> {
        Self::find_slot_mut_in(&mut self.slots_, key)
    }
    fn grow(&mut self) -> Result<(), BadAlloc> {
        let mut old = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut old,
            crate::compat::cpp_try!(self.slots_.len().checked_mul(2).ok_or(BadAlloc)),
            Slot {
                key: kEmptyKey,
                binding: NameBinding::with_category(NameCategory::None, false, None, false, false),
            },
        ));
        mem::swap(&mut old, &mut self.slots_);
        self.slot_mask_ = (self.slots_.len() as u32).wrapping_sub(1);
        for &slot in &old {
            if slot.key != kEmptyKey {
                *self.find_slot_mut(slot.key) = slot;
            }
        }
        Ok(())
    }
    pub fn push(
        &mut self,
        kind: ScopeKind,
        name: Option<&'a Identifier>,
    ) -> Result<ScopeRef<'a>, BadAlloc> {
        let scope = self.make_scope(ExtTag::new_base(kind.0), name);
        crate::compat::cpp_try!(Self::reserve::<Scope<'a>>(self.arena_));
        let scope = crate::compat::cpp_try!(self.scope_arena_.alloc_arena_node(scope));
        self.next_scope_id_ = self.next_scope_id_.wrapping_add(1);
        self.current_ = Some(scope);
        Ok(scope)
    }

    /// `definition` is the definition's index plus one in the parser's
    /// table (0: none), see Scope::enum_definition_index.
    pub fn push_enum(
        &mut self,
        name: Option<&'a Identifier>,
        definition: u32,
    ) -> Result<ScopeRef<'a>, BadAlloc> {
        crate::compat::cpp_try!(Self::reserve::<super::EnumScope<'a>>(self.arena_));
        let scope = crate::compat::cpp_try!(self.scope_arena_.alloc_extended(
            || self.make_scope(ExtTag::new_base(0), name),
            |s| &s.kind_tag,
            definition,
        ));
        self.next_scope_id_ = self.next_scope_id_.wrapping_add(1);
        self.current_ = Some(scope);
        Ok(scope)
    }

    /// The request C++ makes for a `T` record in the syntax arena, made
    /// there and not used: the record itself is in the scope arena (see the
    /// type). Nothing writes or reads the bytes.
    #[inline(always)]
    fn reserve<T>(arena: Reservations<'a>) -> Result<(), BadAlloc> {
        arena.reserve::<T>()
    }

    fn make_scope(&self, kind_tag: ScopeKindTag<'a>, name: Option<&'a Identifier>) -> Scope<'a> {
        let parent = self.current_;
        let uncertain_bases = parent.is_some_and(|p| p.uncertain_bases.get());
        let depth = parent.map_or(0, |p| p.depth.get().wrapping_add(1));
        Scope {
            kind_tag,
            memo: Cell::new(false),
            specialization: Cell::new(false),
            uncertain_bases: Cell::new(uncertain_bases),
            parameter_dependent_bases: Cell::new(false),
            parameter_bases: Cell::new(0),
            fixed_bases: Cell::new(0),
            id: self.next_scope_id_,
            specialization_visit: Cell::new(0),
            name_bits: Cell::new(0),
            parent: Cell::new(parent),
            name,
            edges: Cell::new(None),
            member_of: Cell::new(None),
            visit: Cell::new(0),
            depth: Cell::new(depth),
        }
    }
    pub fn reopen(&mut self, scope: ScopeRef<'a>) {
        let current = self.current();
        scope.parent.set(Some(current));
        scope.depth.set(current.depth.get().wrapping_add(1));
        self.current_ = Some(scope);
    }
    pub fn enter(&mut self, scope: ScopeRef<'a>) -> ScopeRef<'a> {
        let previous = self.current();
        self.current_ = Some(scope);
        previous
    }
    #[inline(always)]
    fn marks(&self, name: &Identifier) -> u8 {
        self.marks_.get(name.id() as usize).copied().unwrap_or(0)
    }
    pub fn ever_template(&self, name: &Identifier) -> bool {
        self.marks(name) & kTemplate != 0
    }
    #[inline(never)]
    pub fn declare(
        &mut self,
        scope: ScopeRef<'a>,
        name: &Identifier,
        binding: NameBinding<'a>,
    ) -> Result<(), BadAlloc> {
        let id = name.id();
        if id as usize >= self.marks_.len() {
            let len = (id.wrapping_add(1) as usize).max(self.marks_.len().wrapping_mul(2));
            crate::compat::cpp_try!(vector::resize(&mut self.marks_, len, 0));
        }
        let scope_record = scope.as_ref();
        let member =
            scope_record.kind() == ScopeKind::Class || scope_record.kind() == ScopeKind::Enum;
        if let Some(mark) = self.marks_.get_mut(id as usize) {
            *mark |= if member {
                kDeclared | kMember
            } else {
                kDeclared
            };
            if binding.category == NameCategory::TypeTemplate
                || binding.category == NameCategory::Concept
                || (binding.category == NameCategory::FunctionTemplate && member)
            {
                *mark |= kTemplate;
            }
            if (binding.category == NameCategory::FunctionTemplate
                || binding.category == NameCategory::Concept)
                && scope_record.kind() == ScopeKind::Namespace
            {
                *mark |= kNamespaceTemplateValue;
            }
        }
        if member {
            crate::compat::cpp_try!(self.touch_name(id));
        }
        let bit = NameBit(name);
        scope_record
            .name_bits
            .set(scope_record.name_bits.get() | bit);
        let key = Self::key_of(scope_record, name);
        let slots_len = self.slots_.len();
        let mut slot = Self::find_slot_mut_in(&mut self.slots_, key);
        if slot.key == kEmptyKey {
            if 2u32.wrapping_mul(self.count_.wrapping_add(1)) as usize > slots_len {
                crate::compat::cpp_try!(self.grow());
                slot = Self::find_slot_mut_in(&mut self.slots_, key);
            }
            slot.key = key;
            slot.binding =
                NameBinding::with_category(NameCategory::None, false, None, false, false);
            self.count_ = self.count_.wrapping_add(1);
        }
        if self.logging_ != 0 {
            crate::compat::cpp_try!(vector::push(
                &mut self.log_,
                LogEntry {
                    key,
                    previous: slot.binding,
                    edge_scope: None,
                    previous_edges: None,
                },
            ));
        }
        slot.binding = Merge(slot.binding, binding);
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.environment_ = self.epoch_;
        if scope_record.specialization.get()
            && binding.category != NameCategory::None
            && let Some(scope_name) = scope_record.name
        {
            let key = Self::category_key(scope, scope_name, name);
            let bit = CategoryBit(binding.category);
            let before = if let Some(bits) = self.categories_.find_mut(&key) {
                let before = *bits;
                *bits |= bit;
                before
            } else {
                let before = self.primary_member(scope, scope_name, name);
                crate::compat::cpp_try!(self.categories_.insert(&key, &(before | bit)));
                before
            };
            let after = before | bit;
            // C++ uint8 operands promote to int before subtraction.
            if (before as i32 & (before as i32 - 1)) == 0
                && (after as i32 & (after as i32 - 1)) != 0
            {
                self.conflicts_ = self.conflicts_.wrapping_add(1);
                crate::compat::cpp_try!(self.mark_member_conflicts(Some(scope_name)));
            }
        }
        Ok(())
    }
    fn template_home(scope: ScopeRef<'a>) -> Option<ScopeRef<'a>> {
        let mut where_ = scope.parent.get();
        while let Some(current) = where_ {
            if current.kind() != ScopeKind::Template {
                break;
            }
            where_ = current.parent.get();
        }
        where_
    }
    fn category_key(
        scope: ScopeRef<'a>,
        templ_name: &Identifier,
        name: &Identifier,
    ) -> CategoryKey {
        let where_ = Self::template_home(scope);
        CategoryKey {
            where_: where_.map_or(0, |w| w.id),
            templ: templ_name.id(),
            name: name.id(),
        }
    }
    fn primary_member(
        &self,
        specialization: ScopeRef<'a>,
        templ_name: &Identifier,
        name: &Identifier,
    ) -> u8 {
        let templ = if let Some(where_) = Self::template_home(specialization) {
            self.own(where_, templ_name)
        } else {
            NameBinding::new()
        };
        let member = if let Some(templ_scope) = templ.scope {
            self.own(templ_scope, name)
        } else {
            NameBinding::new()
        };
        if member.category == NameCategory::None {
            0
        } else {
            CategoryBit(member.category)
        }
    }
    pub fn member_categories_differ(&self, primary: ScopeRef<'a>, name: &Identifier) -> bool {
        let Some(primary_name) = primary.name else {
            return false;
        };
        let Some(&bits) = self
            .categories_
            .get(&Self::category_key(primary, primary_name, name))
        else {
            return false;
        };
        let mut all = bits;
        let own_member = self.own(primary, name);
        if own_member.category != NameCategory::None {
            all |= CategoryBit(own_member.category);
        }
        all &= !CategoryBit(NameCategory::None);
        (all as i32 & (all as i32 - 1)) != 0
    }
    pub fn member_specialized(&self, primary: ScopeRef<'a>, name: &Identifier) -> bool {
        let Some(primary_name) = primary.name else {
            return false;
        };
        self.categories_
            .contains(&Self::category_key(primary, primary_name, name))
    }
    pub fn add_specialization(
        &mut self,
        primary: ScopeRef<'a>,
        specialization: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.add_edge_at(
            primary,
            specialization,
            None,
            true,
            false,
            false,
        ));
        specialization.specialization.set(true);
        Ok(())
    }
    fn mark_member_conflicts(&mut self, name: Option<&Identifier>) -> Result<(), BadAlloc> {
        let Some(name) = name else {
            return Ok(());
        };
        self.any_member_conflicts_ = true;
        let id = name.id();
        if id as usize >= self.marks_.len() {
            let len = (id.wrapping_add(1) as usize).max(self.marks_.len().wrapping_mul(2));
            crate::compat::cpp_try!(vector::resize(&mut self.marks_, len, 0));
        }
        if let Some(mark) = self.marks_.get_mut(id as usize) {
            *mark |= kMemberConflicts;
        }
        Ok(())
    }
    pub fn member_conflicts(&self, name: &Identifier) -> bool {
        self.marks(name) & kMemberConflicts != 0
    }
    #[inline(never)]
    pub fn note_late_primary(&mut self, name: Option<&Identifier>) -> Result<(), BadAlloc> {
        let Some(name) = name else {
            return Ok(());
        };
        let id = name.id();
        if id as usize >= self.marks_.len() {
            let len = (id.wrapping_add(1) as usize).max(self.marks_.len().wrapping_mul(2));
            crate::compat::cpp_try!(vector::resize(&mut self.marks_, len, 0));
        }
        if let Some(mark) = self.marks_.get_mut(id as usize) {
            *mark |= kCompareMembers;
        }
        crate::compat::cpp_try!(self.mark_member_conflicts(Some(name)));
        self.uncertain_ = true;
        Ok(())
    }
    #[inline(never)]
    pub fn note_specialization_base(
        &mut self,
        specialization: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        let Some(name) = specialization.name else {
            return Ok(());
        };
        let id = name.id();
        if id as usize >= self.marks_.len() {
            let len = (id.wrapping_add(1) as usize).max(self.marks_.len().wrapping_mul(2));
            crate::compat::cpp_try!(vector::resize(&mut self.marks_, len, 0));
        }
        if let Some(mark) = self.marks_.get_mut(id as usize) {
            *mark |= kBasedSpecialization | kCompareMembers;
        }
        crate::compat::cpp_try!(self.mark_member_conflicts(Some(name)));
        self.uncertain_ = true;
        Ok(())
    }
    pub fn add_edge(&mut self, from: ScopeRef<'a>, to: ScopeRef<'a>) -> Result<(), BadAlloc> {
        self.add_edge_at(from, to, None, false, false, false)
    }
    pub fn add_new_edge(&mut self, from: ScopeRef<'a>, to: ScopeRef<'a>) -> Result<(), BadAlloc> {
        self.add_edge_at(from, to, None, true, false, false)
    }
    #[inline(never)]
    pub fn add_using_directive(
        &mut self,
        from: ScopeRef<'a>,
        nominated: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        let mut at = from;
        let mut other = nominated;
        while at.depth.get() > other.depth.get() {
            at = at.parent.get().expect("parent");
        }
        while other.depth.get() > at.depth.get() {
            other = other.parent.get().expect("parent");
        }
        while at != other {
            at = at.parent.get().expect("parent");
            other = other.parent.get().expect("parent");
        }
        while at.kind() != ScopeKind::Namespace {
            at = at.parent.get().expect("parent");
        }
        self.add_edge_at(from, nominated, Some(at), false, false, false)
    }
    #[inline(never)]
    pub fn add_base_edge(
        &mut self,
        from: ScopeRef<'a>,
        to: ScopeRef<'a>,
        dependent: bool,
        specialization: bool,
        reached: &mut PointerMap,
    ) -> Result<(), BadAlloc> {
        const kScannedEdges: usize = 8;
        if reached.size() == 0 {
            let mut edges = 0;
            let mut edge = from.edges.get();
            while let Some(current) = edge {
                if edges >= kScannedEdges {
                    break;
                }
                edges += 1;
                edge = current.next;
            }
            if edges < kScannedEdges {
                crate::compat::cpp_try!(self.add_edge_at(
                    from,
                    to,
                    None,
                    false,
                    dependent,
                    specialization,
                ));
                return Ok(());
            }
            let mut edge = from.edges.get();
            while let Some(current) = edge {
                let target_ptr = current.target.as_ptr().cast_const().cast();
                let old = reached.find(target_ptr);
                let kind = 1u32
                    << ((if current.dependent { 0 } else { 1 })
                        | (if current.specialization { 2 } else { 0 }));
                crate::compat::cpp_try!(reached.set(
                    target_ptr,
                    (if old == PointerMap::kMissing { 0 } else { old }) | kind,
                ));
                edge = current.next;
            }
        }
        let to_ptr = to.as_ptr().cast_const().cast();
        let known = reached.find(to_ptr);
        let sufficient =
            (if dependent { 0xf } else { 0xa }) & (if specialization { 0xc } else { 0xf });
        if known != PointerMap::kMissing && (known & sufficient) != 0 {
            return Ok(());
        }
        crate::compat::cpp_try!(self.add_edge_at(from, to, None, true, dependent, specialization));
        let kind = 1u32 << ((if dependent { 0 } else { 1 }) | (if specialization { 2 } else { 0 }));
        crate::compat::cpp_try!(reached.set(
            to_ptr,
            (if known == PointerMap::kMissing {
                0
            } else {
                known
            }) | kind,
        ));
        Ok(())
    }
    fn add_edge_at(
        &mut self,
        from: ScopeRef<'a>,
        to: ScopeRef<'a>,
        at: Option<ScopeRef<'a>>,
        fresh: bool,
        dependent: bool,
        specialization: bool,
    ) -> Result<(), BadAlloc> {
        let mut edge = if fresh { None } else { from.edges.get() };
        while let Some(current) = edge {
            if current.target == to
                && (dependent || !current.dependent)
                && (!specialization || current.specialization)
            {
                return Ok(());
            }
            edge = current.next;
        }
        if self.logging_ != 0 {
            crate::compat::cpp_try!(vector::push(
                &mut self.log_,
                LogEntry {
                    key: 0,
                    previous: NameBinding::with_category(
                        NameCategory::None,
                        false,
                        None,
                        false,
                        false,
                    ),
                    edge_scope: Some(from),
                    previous_edges: from.edges.get(),
                },
            ));
        }
        if from.memo.get() {
            self.edge_epoch_ = self.edge_epoch_.wrapping_add(1);
        }
        crate::compat::cpp_try!(Self::reserve::<ScopeEdge<'a>>(self.arena_));
        let edge = crate::compat::cpp_try!(self.scope_arena_.alloc_arena_node(ScopeEdge {
            target: to,
            at,
            next: from.edges.get(),
            dependent,
            specialization,
        }));
        from.edges.set(Some(edge));
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.environment_ = self.epoch_;
        Ok(())
    }
    #[inline(never)]
    pub fn complete_class(&mut self, scope: ScopeRef<'a>, templated: bool) {
        scope.memo.set(!templated);
        let mut edge = scope.edges.get();
        while let Some(current) = edge {
            if !scope.memo.get() {
                break;
            }
            scope.memo.set(
                current.target.kind() == ScopeKind::Class
                    && current.target.memo.get()
                    && !current.dependent,
            );
            edge = current.next;
        }
    }
    fn touch_name(&mut self, id: u32) -> Result<(), BadAlloc> {
        if self.marks_.get(id as usize).copied().unwrap_or(0) & kMemo == 0 {
            return Ok(());
        }
        if id as usize >= self.name_epochs_.len() {
            let len = (id.wrapping_add(1) as usize).max(self.name_epochs_.len().wrapping_mul(2));
            crate::compat::cpp_try!(vector::resize(&mut self.name_epochs_, len, 0));
        }
        if let Some(epoch) = self.name_epochs_.get_mut(id as usize) {
            *epoch = epoch.wrapping_add(1);
        }
        Ok(())
    }
    fn name_epoch(&self, name: &Identifier) -> u32 {
        self.name_epochs_
            .get(name.id() as usize)
            .copied()
            .unwrap_or(0)
    }
    fn undone(&mut self, entry: LogEntry<'a>) -> Result<(), BadAlloc> {
        if let Some(edge_scope) = entry.edge_scope {
            if edge_scope.kind() == ScopeKind::Class {
                self.edge_epoch_ = self.edge_epoch_.wrapping_add(1);
            }
        } else {
            crate::compat::cpp_try!(self.touch_name(entry.key as u32));
        }
        Ok(())
    }
    fn memo_key(scope: &Scope<'_>, query: &Query<'_>) -> u64 {
        Self::key_of(scope, query.name) | if query.prefix_only { 1u64 << 31 } else { 0 }
    }
    fn memo_limit(&self) -> usize {
        (1usize << 16).max((self.count_ as usize).wrapping_mul(4))
    }
    // A transient source pointer becomes an index, consumed before any later
    // memo growth. The kept storage, probes and insertion timing stay identical.
    fn memo_slot(&mut self, key: u64, insert: bool) -> Result<Option<usize>, BadAlloc> {
        let limit = self.memo_limit();
        if insert
            && self.memo_count_.wrapping_add(1).wrapping_mul(2) as usize > self.memo_.len()
            && (self.memo_count_ as usize) < limit
        {
            let mut old = Vec::new();
            crate::compat::cpp_try!(vector::resize(
                &mut old,
                1024usize.max(crate::compat::cpp_try!(
                    self.memo_.len().checked_mul(2).ok_or(BadAlloc)
                )),
                MemoSlot {
                    key: kEmptyKey,
                    result: NameBinding::new(),
                    name_epoch: 0,
                    edge_epoch: 0,
                },
            ));
            mem::swap(&mut old, &mut self.memo_);
            self.memo_count_ = 0;
            for &slot in &old {
                if slot.key != kEmptyKey
                    && let Some(index) = crate::compat::cpp_try!(self.memo_slot(slot.key, true))
                    && let Some(dst) = self.memo_.get_mut(index)
                {
                    *dst = slot;
                }
            }
        }
        let memo = self.memo_.as_mut_slice();
        let Some(mask) = memo.len().checked_sub(1) else {
            return Ok(None);
        };
        let mut index = ((key.wrapping_mul(0x9E3779B97F4A7C15) >> 40) as usize) & mask;
        loop {
            let slot_key = memo[index].key;
            if slot_key == key {
                return Ok(Some(index));
            }
            if slot_key == kEmptyKey {
                break;
            }
            index = index.wrapping_add(1) & mask;
        }
        if !insert || self.memo_count_ as usize >= limit {
            return Ok(None);
        }
        self.memo_count_ = self.memo_count_.wrapping_add(1);
        memo[index].key = key;
        Ok(Some(index))
    }
    #[inline(never)]
    pub fn undo_to(&mut self, mark: u32) -> Result<(), BadAlloc> {
        while self.log_.len() > mark as usize {
            let entry = *self.log_.last().unwrap();
            crate::compat::cpp_try!(self.undone(entry));
            if let Some(edge_scope) = entry.edge_scope {
                edge_scope.edges.set(entry.previous_edges);
            } else {
                self.find_slot_mut(entry.key).binding = entry.previous;
            }
            self.log_.pop();
        }
        Ok(())
    }
    #[inline(never)]
    pub fn detach(&mut self, mark: u32, changes: &mut Vec<Change<'a>>) -> Result<(), BadAlloc> {
        let first = changes.len();
        while self.log_.len() > mark as usize {
            let entry = *self.log_.last().unwrap();
            crate::compat::cpp_try!(self.undone(entry));
            let mut change = Change {
                entry,
                binding: NameBinding::with_category(NameCategory::None, false, None, false, false),
                edges: None,
            };
            if let Some(edge_scope) = entry.edge_scope {
                change.edges = edge_scope.edges.get();
                edge_scope.edges.set(entry.previous_edges);
            } else {
                let slot = self.find_slot_mut(entry.key);
                change.binding = slot.binding;
                slot.binding = entry.previous;
            }
            crate::compat::cpp_try!(vector::push(changes, change));
            self.log_.pop();
        }
        changes[first..].reverse();
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.environment_ = self.epoch_;
        Ok(())
    }
    #[inline(never)]
    pub fn reattach(
        &mut self,
        changes: &[Change<'a>],
        begin: usize,
        end: usize,
    ) -> Result<(), BadAlloc> {
        for &change in changes.get(begin..end).unwrap_or(&[]) {
            crate::compat::cpp_try!(self.undone(change.entry));
            if let Some(edge_scope) = change.entry.edge_scope {
                edge_scope.edges.set(change.edges);
            } else {
                self.find_slot_mut(change.entry.key).binding = change.binding;
            }
            if self.logging_ != 0 {
                crate::compat::cpp_try!(vector::push(&mut self.log_, change.entry));
            }
        }
        self.epoch_ = self.epoch_.wrapping_add(1);
        self.environment_ = self.epoch_;
        Ok(())
    }
    pub fn own(&self, scope: ScopeRef<'a>, name: &Identifier) -> NameBinding<'a> {
        self.own_binding(&scope, name)
    }

    #[inline(always)]
    fn own_binding_opt(&self, scope: &Scope<'a>, name: &Identifier) -> Option<NameBinding<'a>> {
        if scope.name_bits.get() & NameBit(name) == 0 {
            return None;
        }
        let slots = self.slots_.as_slice();
        let mask = slots.len().checked_sub(1)?;
        let key = Self::key_of(scope, name);
        let mut index = ((key.wrapping_mul(0x9E3779B97F4A7C15) >> 40) as usize) & mask;
        loop {
            let slot = slots[index];
            if slot.key == key {
                return Some(slot.binding);
            }
            if slot.key == kEmptyKey {
                return None;
            }
            index = index.wrapping_add(1) & mask;
        }
    }

    #[inline(always)]
    fn own_binding(&self, scope: &Scope<'a>, name: &Identifier) -> NameBinding<'a> {
        self.own_binding_opt(scope, name).unwrap_or_default()
    }
    fn query<'name>(
        &mut self,
        name: &'name Identifier,
        prefix_only: bool,
        namespace_only: bool,
    ) -> Query<'name> {
        let bits = self.marks(name);
        self.next_visit_ = self.next_visit_.wrapping_add(1);
        Query {
            name,
            prefix_only,
            namespace_only,
            visit: self.next_visit_,
            member: bits & kMember != 0,
            memoized: bits & kMemo != 0,
            specialization: false,
        }
    }
    fn search(
        &mut self,
        scope: ScopeRef<'a>,
        query: &mut Query<'_>,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        let namespace_only = query.namespace_only;
        if namespace_only {
            std::hint::cold_path();
        }
        let scope = scope.as_ref();
        if namespace_only && scope.kind() == ScopeKind::Class {
            return Ok(NameBinding::new());
        }
        if scope.visit.get() == query.visit
            && (!query.specialization || scope.specialization_visit.get() == query.visit)
        {
            return Ok(NameBinding::with_category(
                NameCategory::None,
                false,
                None,
                false,
                false,
            ));
        }
        scope.visit.set(query.visit);
        if query.specialization {
            scope.specialization_visit.set(query.visit);
        }
        if let Some(binding) = self.own_binding_opt(scope, query.name)
            && Found(binding, query.prefix_only, query.namespace_only)
        {
            return Ok(binding);
        }
        if scope.kind() == ScopeKind::Class && !query.member {
            return Ok(NameBinding::new());
        }
        let mut kept = false;
        if scope.memo.get() && query.memoized {
            let slot = crate::compat::cpp_try!(self.memo_slot(Self::memo_key(scope, query), false));
            if let Some(entry) = slot.and_then(|index| self.memo_.get(index))
                && entry.name_epoch == self.name_epoch(query.name)
                && entry.edge_epoch == self.edge_epoch_
            {
                return Ok(entry.result);
            }
            kept = slot.is_some();
        }
        let mut result = NameBinding::new();
        let mut edge = scope.edges.get();
        while let Some(current) = edge {
            if result.category != NameCategory::None {
                break;
            }
            if !current.dependent || query.specialization {
                let saved = query.specialization;
                query.specialization = saved || current.specialization;
                result = crate::compat::cpp_try!(self.search(current.target, query));
                query.specialization = saved;
            }
            edge = current.next;
        }
        if scope.memo.get() && (kept || (self.memo_count_ as usize) < self.memo_limit()) {
            let key = Self::memo_key(scope, query);
            if let Some(index) = crate::compat::cpp_try!(self.memo_slot(key, true)) {
                let name_epoch = self.name_epoch(query.name);
                let edge_epoch = self.edge_epoch_;
                if let Some(entry) = self.memo_.get_mut(index) {
                    *entry = MemoSlot {
                        key,
                        result,
                        name_epoch,
                        edge_epoch,
                    };
                    if let Some(mark) = self.marks_.get_mut(query.name.id() as usize) {
                        *mark |= kMemo;
                    }
                    query.memoized = true;
                }
            }
        }
        Ok(result)
    }
    fn search_class_context(
        &mut self,
        scope: ScopeRef<'a>,
        query: &mut Query<'_>,
        home: &mut Option<ScopeRef<'a>>,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        let mut s = Some(scope);
        while let Some(current) = s {
            if current.kind() == ScopeKind::Namespace {
                break;
            }
            if current.kind() != ScopeKind::Template {
                let binding = crate::compat::cpp_try!(self.search(current, query));
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
            }
            s = if current.kind() == ScopeKind::Class && current.member_of.get().is_some() {
                current.member_of.get()
            } else {
                current.parent.get()
            };
        }
        *home = s;
        Ok(NameBinding::new())
    }
    #[inline(never)]
    fn push_pending_edge(&mut self, edge: EdgeRef<'a>) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::push(&mut self.pending_, edge));
        heap::push_heap(&mut self.pending_, |a, b| Shallower(a, b));
        Ok(())
    }
    #[inline(never)]
    fn drain_pending_edges(
        &mut self,
        depth: u32,
        query: &mut Query<'_>,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        while let Some(&edge) = self.pending_.first() {
            let Some(at) = edge.at else {
                break;
            };
            if at.depth.get() != depth {
                break;
            }
            heap::pop_heap(&mut self.pending_, |a, b| Shallower(a, b));
            if let Some(edge) = self.pending_.pop() {
                let binding = crate::compat::cpp_try!(self.search(edge.target, query));
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
            }
        }
        Ok(NameBinding::new())
    }
    fn search_level(
        &mut self,
        scope: ScopeRef<'a>,
        query: &mut Query<'_>,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        if scope.kind() == ScopeKind::Class {
            let binding = crate::compat::cpp_try!(self.search(scope, query));
            if binding.category != NameCategory::None {
                return Ok(binding);
            }
        } else if scope.visit.get() != query.visit {
            scope.visit.set(query.visit);
            if let Some(binding) = self.own_binding_opt(&scope, query.name)
                && Found(binding, query.prefix_only, query.namespace_only)
            {
                return Ok(binding);
            }
            let mut edge = scope.edges.get();
            while let Some(current) = edge {
                if current.at.is_none() {
                    let binding = crate::compat::cpp_try!(self.search(current.target, query));
                    if binding.category != NameCategory::None {
                        return Ok(binding);
                    }
                } else {
                    crate::compat::cpp_try!(self.push_pending_edge(current));
                }
                edge = current.next;
            }
        }
        if !self.pending_.is_empty() {
            return self.drain_pending_edges(scope.depth.get(), query);
        }
        Ok(NameBinding::new())
    }
    #[inline(never)]
    pub fn lookup(
        &mut self,
        name: &Identifier,
        prefix_only: bool,
        namespace_only: bool,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lookups_ = self.lookups_.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        self.lookups_.pre_increment();
        if self.marks(name) & kDeclared == 0 {
            return Ok(NameBinding::with_category(
                NameCategory::None,
                false,
                None,
                false,
                false,
            ));
        }
        let mut query = self.query(name, prefix_only, namespace_only);
        self.pending_.clear();
        let mut home: Option<ScopeRef<'a>> = None;
        let mut scope = self.current_;
        while let Some(current) = scope {
            if self.c_source_ && current.kind() == ScopeKind::Class {
                scope = current.parent.get();
                continue;
            }
            if let Some(h) = home
                && current.kind() == ScopeKind::Namespace
            {
                home = None;
                let mut outer = Some(h);
                while let Some(o) = outer {
                    if o.depth.get() <= current.depth.get() {
                        break;
                    }
                    outer = o.parent.get();
                }
                if outer == Some(current) {
                    let mut inner = Some(h);
                    while let Some(level) = inner {
                        if level == current {
                            break;
                        }
                        let binding = crate::compat::cpp_try!(self.search_level(level, &mut query));
                        if binding.category != NameCategory::None {
                            return Ok(binding);
                        }
                        inner = level.parent.get();
                    }
                }
            }
            let binding = crate::compat::cpp_try!(self.search_level(current, &mut query));
            if binding.category != NameCategory::None {
                return Ok(binding);
            }
            if let Some(member_of) = current.member_of.get() {
                let binding = crate::compat::cpp_try!(
                    self.search_class_context(member_of, &mut query, &mut home)
                );
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
            }
            scope = current.parent.get();
        }
        Ok(NameBinding::with_category(
            NameCategory::None,
            false,
            None,
            false,
            false,
        ))
    }
    #[inline(never)]
    pub fn lookup_in(
        &mut self,
        scope: ScopeRef<'a>,
        name: &Identifier,
        prefix_only: bool,
        specialization: bool,
        namespace_only: bool,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lookups_ = self.lookups_.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        self.lookups_.pre_increment();
        if self.marks(name) & kDeclared == 0 {
            return Ok(NameBinding::with_category(
                NameCategory::None,
                false,
                None,
                false,
                false,
            ));
        }
        let mut query = self.query(name, prefix_only, namespace_only);
        query.specialization = specialization;
        let mut result = crate::compat::cpp_try!(self.search(scope, &mut query));
        if specialization
            && result.category != NameCategory::None
            && let Some(scope_name) = scope.name
            && (self.conflicts_ != 0 || self.marks(scope_name) & kCompareMembers != 0)
        {
            let bits = self
                .categories_
                .get(&Self::category_key(scope, scope_name, name))
                .copied();
            let based = self.marks(scope_name) & kBasedSpecialization != 0;
            let primary = if bits.is_some() || based {
                self.own(scope, name)
            } else {
                NameBinding::new()
            };
            if bits.is_some() || primary.category != NameCategory::None {
                let mut all = bits.unwrap_or(0);
                if primary.category != NameCategory::None {
                    all |= CategoryBit(primary.category);
                }
                let mut edge = if based { scope.edges.get() } else { None };
                while let Some(current) = edge {
                    if !current.target.specialization.get() || current.target.edges.get().is_none()
                    {
                        edge = current.next;
                        continue;
                    }
                    let mut inherited = self.query(name, prefix_only, false);
                    inherited.specialization = true;
                    let found =
                        crate::compat::cpp_try!(self.search(current.target, &mut inherited));
                    if found.category != NameCategory::None {
                        all |= CategoryBit(found.category);
                    }
                    edge = current.next;
                }
                all &= !CategoryBit(result.category) & !CategoryBit(NameCategory::None);
                if all != 0 {
                    result.conflicted = true;
                    result.alternatives = all;
                }
            }
        }
        Ok(result)
    }
    #[cold]
    fn namespace_overloads(
        &mut self,
        scope: ScopeRef<'a>,
        query: &mut Query<'_>,
        depth: u32,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        let current = scope.as_ref();
        if current.visit.get() == query.visit {
            return Ok(NameBinding::new());
        }
        current.visit.set(query.visit);
        let mut binding = self.own_binding(current, query.name);
        let mut edge = current.edges.get();
        while let Some(link) = edge {
            if binding.category != NameCategory::None && binding.category != NameCategory::Value {
                break;
            }
            if link.at.is_some_and(|at| at.depth.get() < depth) {
                crate::compat::cpp_try!(vector::push(&mut self.pending_, link));
                heap::push_heap(&mut self.pending_, |a, b| Shallower(a, b));
                edge = link.next;
                continue;
            }
            let found =
                crate::compat::cpp_try!(self.namespace_overloads(link.target, query, depth));
            if binding.category == NameCategory::None
                || found.category == NameCategory::FunctionTemplate
            {
                binding = found;
            }
            edge = link.next;
        }
        Ok(binding)
    }
    #[cold]
    fn search_template_level(
        &mut self,
        scope: ScopeRef<'a>,
        query: &mut Query<'_>,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        let current = scope.as_ref();
        let mut binding = NameBinding::with_category(NameCategory::None, false, None, false, false);
        let overloads = current.kind() == ScopeKind::Namespace;
        if current.kind() == ScopeKind::Class {
            binding = crate::compat::cpp_try!(self.search(scope, query));
            if binding.category != NameCategory::None {
                return Ok(binding);
            }
        } else if current.visit.get() != query.visit {
            current.visit.set(query.visit);
            binding = self.own_binding(current, query.name);
            if Found(binding, query.prefix_only, query.namespace_only)
                && !(overloads && binding.category == NameCategory::Value)
            {
                return Ok(binding);
            }
            if !Found(binding, query.prefix_only, query.namespace_only) {
                binding = NameBinding::with_category(NameCategory::None, false, None, false, false);
            }
            let mut edge = current.edges.get();
            while let Some(link) = edge {
                if binding.category != NameCategory::None
                    && !(overloads && binding.category == NameCategory::Value)
                {
                    break;
                }
                if link.at.is_none() {
                    let found = if overloads {
                        crate::compat::cpp_try!(self.namespace_overloads(
                            link.target,
                            query,
                            current.depth.get(),
                        ))
                    } else {
                        crate::compat::cpp_try!(self.search(link.target, query))
                    };
                    if binding.category == NameCategory::None
                        || found.category == NameCategory::FunctionTemplate
                    {
                        binding = found;
                    }
                } else {
                    crate::compat::cpp_try!(vector::push(&mut self.pending_, link));
                    heap::push_heap(&mut self.pending_, |a, b| Shallower(a, b));
                }
                edge = link.next;
            }
            if binding.category != NameCategory::None
                && !(overloads && binding.category == NameCategory::Value)
            {
                return Ok(binding);
            }
        }
        while let Some(&edge) = self.pending_.first() {
            let Some(at) = edge.at else {
                break;
            };
            if at.depth.get() != current.depth.get() {
                break;
            }
            heap::pop_heap(&mut self.pending_, |a, b| Shallower(a, b));
            let Some(link) = self.pending_.pop() else {
                break;
            };
            let found = if overloads {
                crate::compat::cpp_try!(self.namespace_overloads(
                    link.target,
                    query,
                    current.depth.get(),
                ))
            } else {
                crate::compat::cpp_try!(self.search(link.target, query))
            };
            if binding.category == NameCategory::None
                || found.category == NameCategory::FunctionTemplate
            {
                binding = found;
            }
            if binding.category != NameCategory::None
                && !(overloads && binding.category == NameCategory::Value)
            {
                return Ok(binding);
            }
        }
        Ok(binding)
    }
    #[cold]
    pub(super) fn lookup_template(
        &mut self,
        name: &Identifier,
    ) -> Result<NameBinding<'a>, BadAlloc> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lookups_ = self.lookups_.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        self.lookups_.pre_increment();
        if self.marks(name) & kDeclared == 0 {
            return Ok(NameBinding::with_category(
                NameCategory::None,
                false,
                None,
                false,
                false,
            ));
        }
        let mut query = self.query(name, false, false);
        self.pending_.clear();
        let mut home: Option<ScopeRef<'a>> = None;
        let mut scope = self.current_;
        while let Some(current) = scope {
            if let Some(h) = home
                && current.kind() == ScopeKind::Namespace
            {
                home = None;
                let mut outer = Some(h);
                while let Some(parent) = outer {
                    if parent.depth.get() <= current.depth.get() {
                        break;
                    }
                    outer = parent.parent.get();
                }
                if outer == Some(current) {
                    let mut inner = Some(h);
                    while let Some(level) = inner {
                        if level == current {
                            break;
                        }
                        let binding =
                            crate::compat::cpp_try!(self.search_template_level(level, &mut query));
                        if binding.category != NameCategory::None {
                            return Ok(binding);
                        }
                        inner = level.parent.get();
                    }
                }
            }
            let binding = crate::compat::cpp_try!(self.search_template_level(current, &mut query));
            if binding.category != NameCategory::None {
                return Ok(binding);
            }
            if let Some(member_of) = current.member_of.get() {
                let binding = crate::compat::cpp_try!(
                    self.search_class_context(member_of, &mut query, &mut home)
                );
                if binding.category != NameCategory::None {
                    return Ok(binding);
                }
            }
            scope = current.parent.get();
        }
        Ok(NameBinding::with_category(
            NameCategory::None,
            false,
            None,
            false,
            false,
        ))
    }
    pub fn unqualified_template(&mut self, name: &Identifier) -> Result<bool, BadAlloc> {
        Ok(self.marks(name) & kNamespaceTemplateValue != 0
            && crate::compat::cpp_try!(self.lookup_template(name)).category
                == NameCategory::FunctionTemplate)
    }
}
