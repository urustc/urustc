//! Translation of dev/src/sema/lookup.cpp.
//! Safe graph traversal and lookup tables over monotonic arena records.
#![forbid(unsafe_code)]
use super::super::entity_records_h::{
    BaseClass, ClassEntity, Entity, EntityKind, NamespaceAliasEntity, NamespaceEntity,
    NamespaceList, TemplateParameterEntity,
};
use super::super::flat_map_h::{FlatMap, FlatMapHash};
use super::super::function_records_h::FunctionEntity;
use super::super::identifier_table_h::Identifier;
use super::super::semantic_graph_h::{
    Binding, BindingKind, FunctionList, NameEntry, Scope, ScopeKind,
};
use super::super::semantic_types_h::{Type, TypeKind};
#[cfg(feature = "telemetry-off")]
use super::super::telemetry_h::Counter;
use super::super::template_records_h::TemplateRole;
use super::*;
use crate::compat::node::Must as _;
// NullCounter has no numeric conversion in the source telemetry-off arm.
macro_rules! counter_zero {
    () => {{
        #[cfg(not(feature = "telemetry-off"))]
        {
            0
        }
        #[cfg(feature = "telemetry-off")]
        {
            Counter::from_value(0)
        }
    }};
}
// The counters are Cell members of the lookup: read, increment, store.
macro_rules! counter_increment {
    ($cell:expr) => {{
        #[cfg(not(feature = "telemetry-off"))]
        {
            $cell.set($cell.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut value = $cell.get();
            value.pre_increment();
            $cell.set(value);
        }
    }};
}

use crate::compat::arena_h::{ArenaGrowBuf, ArenaNode, ExtendedRecord, MonotonicArena};
use crate::compat::arena_link::SameArenaLink;
use crate::compat::derived::GraphRef;
use crate::compat::reentrant::{ScopedChain, Slot as MemberSlotCell};
use crate::compat::zeroed_slots::{
    EntryRef, KeyHash64, MonotonicKeyedEntries, PairSlot, PowerOfTwoZeroedSlots, QuadSlot,
};
use crate::compat::{BadAlloc, bit_vector::BitVector, byte_string::StringError, vector};
use std::{cell::Cell, ptr};

#[inline(always)]
fn NameBit(name: &Identifier) -> u64 {
    1u64 << (name.hash() >> 26)
}

#[inline(always)]
fn Mix64(mut key: u64) -> u64 {
    key = key.wrapping_mul(0x9e3779b97f4a7c15);
    key ^ (key >> 32)
}

#[inline(always)]
fn IsNamespaceBinding(binding: &Binding) -> bool {
    binding.kind == BindingKind::Namespace || binding.kind == BindingKind::NamespaceAlias
}

#[inline(always)]
fn UnitedVirtualBase(a: u32, b: u32) -> u32 {
    if a == 0 {
        b
    } else if b == 0 || a == b {
        a
    } else {
        kSeveralVirtualBases
    }
}

#[inline(always)]
fn Visible<'g>(binding: Option<ArenaNode<'g, Binding>>) -> Option<ArenaNode<'g, Binding>> {
    binding.filter(|b| !b.as_ref().invisible())
}

#[inline(always)]
fn KeepOrdinal(binding: &Binding, earlier: Option<&Binding>) {
    if let Some(earlier) = earlier
        && !earlier.invisible()
        && earlier.entity.ptr() == binding.entity.ptr()
        && earlier.ordinal.get() < binding.ordinal.get()
    {
        binding.ordinal.set(earlier.ordinal.get());
    }
}

#[inline(always)]
fn NearestNamespace(mut scope: Option<&Scope>) -> Option<&Scope> {
    while let Some(current) = scope {
        if current.kind == ScopeKind::Namespace {
            return Some(current);
        }
        scope = current.parent.get();
    }
    None
}

#[inline(always)]
fn Depth(scope: &Scope) -> u32 {
    scope.entity.get_as::<NamespaceEntity>().must().depth.get()
}

#[inline(always)]
fn IsCompleteClass(scope: &Scope) -> bool {
    scope
        .entity
        .get_as::<ClassEntity>()
        .is_some_and(|class| class.complete.get())
}

#[inline(always)]
fn BasesOf(scope: &Scope) -> Option<&BaseClass> {
    scope.entity.get_as::<ClassEntity>().must().bases.get()
}

#[inline(always)]
fn DependentClassScope(mut scope: Option<&Scope>) -> bool {
    while let Some(current) = scope {
        if current.kind != ScopeKind::Class {
            break;
        }
        match current.entity.get_as::<ClassEntity>() {
            None => return true,
            Some(class) if !class.templ.is_null() => return true,
            Some(_) => {}
        }
        scope = current.parent.get();
    }
    scope.is_some_and(|s| s.kind != ScopeKind::Namespace)
}

#[inline(always)]
fn Converges(own: &Binding, nominated: &Binding) -> bool {
    own.kind == BindingKind::TypeAlias
        && nominated.kind == BindingKind::TypeAlias
        && ptr::eq(
            own.r#type.get().must().canonical_type(),
            nominated.r#type.get().must().canonical_type(),
        )
}

fn DesignatedType(binding: &Binding) -> *const Type {
    let entity = binding.entity.handle();
    let mut r#type: Option<&Type> = None;
    if binding.kind == BindingKind::TypeAlias {
        r#type = if entity.is_some_and(|e| e.kind() == EntityKind::AliasTemplate) {
            None
        } else {
            binding.r#type.get()
        };
    } else if binding.kind == BindingKind::Type
        && let Some(entity) = entity
        && (entity.kind() == EntityKind::Enum
            || entity.downcast::<ClassEntity>().is_some_and(|class| {
                class
                    .templ
                    .get()
                    .is_none_or(|templ| templ.role.get() != TemplateRole::Template)
            }))
    {
        r#type = entity.get().r#type.get();
    }
    if let Some(ty) = r#type
        && ty.kind != TypeKind::Template
        && ty.kind != TypeKind::TemplateTemplateParameter
    {
        ptr::from_ref(ty.canonical_type())
    } else {
        ptr::null()
    }
}

#[cold]
#[inline(never)]
fn DesignateOne(a: &Binding, b: &Binding) -> bool {
    let type_a = a.kind == BindingKind::Type || a.kind == BindingKind::TypeAlias;
    let type_b = b.kind == BindingKind::Type || b.kind == BindingKind::TypeAlias;
    if type_a || type_b {
        let designated = if type_a && type_b {
            DesignatedType(a)
        } else {
            ptr::null()
        };
        return !designated.is_null() && designated == DesignatedType(b);
    }
    if !IsNamespaceBinding(a) || !IsNamespaceBinding(b) {
        return false;
    }
    let first = if a.kind == BindingKind::NamespaceAlias {
        a.entity
            .get_as::<NamespaceAliasEntity>()
            .must()
            .target
            .ptr()
            .cast::<Entity>()
    } else {
        a.entity.ptr()
    };
    let second = if b.kind == BindingKind::NamespaceAlias {
        b.entity
            .get_as::<NamespaceAliasEntity>()
            .must()
            .target
            .ptr()
            .cast::<Entity>()
    } else {
        b.entity.ptr()
    };
    first == second
}

fn SameTemplateInjectedNames(a: &Binding, b: &Binding) -> bool {
    let names = [a, b];
    let mut templates = [ptr::null_mut(); 2];
    for i in 0..2 {
        let Some(class) = names[i].entity.get_as::<ClassEntity>() else {
            return false;
        };
        if names[i].declared_in.ptr() != class.scope.ptr() {
            return false;
        }
        let Some(facts) = class.templ.get() else {
            return false;
        };
        if facts.role.get() != TemplateRole::Specialization {
            return false;
        }
        templates[i] = facts.pattern.ptr();
    }
    templates[0] == templates[1]
}

#[inline(always)]
fn lookup_result_to_row<'g>(result: LookupResult<'g>) -> LookupResultRow<'g> {
    QuadSlot::new(
        result.binding,
        result.functions,
        [
            result.ambiguous,
            result.injected_template,
            result.shared,
            result.redeclared,
        ],
        result.virtual_base,
    )
}

#[inline(always)]
fn lookup_result_from_row<'g>(row: LookupResultRow<'g>) -> LookupResult<'g> {
    LookupResult {
        binding: row.first,
        functions: row.second,
        ambiguous: row.third[0],
        injected_template: row.third[1],
        shared: row.third[2],
        redeclared: row.third[3],
        virtual_base: row.fourth,
    }
}

enum OverloadTarget<'g> {
    None,
    OverloadSlot(usize),
    TemplateOverload,
    Variant(ArenaNode<'g, OverloadVariant<'g>>),
}

// Added by the namelookup lane: the analyzer's names_ owner lends the lookup
// it addresses as &NameLookup (`self.names_.find(..)`). Every NameLookup
// method takes &self and lends no reference into a changing member past its
// call, so shared borrows of the lookup may overlap freely.
impl crate::compat::reentrant::SharedOwnerTarget for NameLookup<'_> {}

struct MixKey64;
impl KeyHash64 for MixKey64 {
    #[inline(always)]
    fn hash_key(key: u64) -> usize {
        Mix64(key) as usize
    }
}

impl<'g> NameLookup<'g> {
    #[inline(never)]
    pub fn new(arena: MonotonicArena<'g>) -> Result<Self, BadAlloc> {
        let table = crate::compat::cpp_try!(MonotonicKeyedEntries::new(1024));
        let overloads = crate::compat::cpp_try!(PowerOfTwoZeroedSlots::new_power_of_two(256));
        let members = crate::compat::cpp_try!(PowerOfTwoZeroedSlots::new_power_of_two(256));
        Ok(Self {
            parameter_prefix_: ScopedChain::new(),
            arena_: arena,
            default_parameter_root_index_: MemberSlotCell::new(
                super::super::pointer_map_h::PointerMap::new(),
            ),
            default_parameter_roots_: MemberSlotCell::new(Vec::new()),
            count_: Cell::new(0),
            visit_: Cell::new(0),
            lookups_: Cell::new(counter_zero!()),
            limited_lookups_: Cell::new(counter_zero!()),
            dependent_uses_: Cell::new(0),
            value_parameter_uses_: Cell::new(0),
            limit_: Cell::new(Self::kNoLimit),
            c_source_: Cell::new(false),
            checkpoints_: MemberSlotCell::new(FlatMap::new()),
            newer_: MemberSlotCell::new(Vec::new()),
            friends_: MemberSlotCell::new(FlatMap::new()),
            pending_: MemberSlotCell::new(Vec::new()),
            frontier_: MemberSlotCell::new(Vec::new()),
            level_: MemberSlotCell::new(Vec::new()),
            next_level_: MemberSlotCell::new(Vec::new()),
            overloads_: overloads,
            overload_count_: Cell::new(0),
            template_overloads_: MemberSlotCell::new(FlatMap::new()),
            overload_variants_: MemberSlotCell::new(FlatMap::new()),
            variants_by_entity_: MemberSlotCell::new(FlatMap::new()),
            imported_functions_: MemberSlotCell::new(FlatMap::new()),
            members_: members,
            member_count_: Cell::new(0),
            member_names_: MemberSlotCell::new(BitVector::new()),
            member_epochs_: MemberSlotCell::new(Vec::new()),
            cached_names_: MemberSlotCell::new(BitVector::new()),
            frames_: MemberSlotCell::new(Vec::new()),
            base_stack_: MemberSlotCell::new(Vec::new()),
            base_visit_: Cell::new(0),
            union_visit_: Cell::new(0),
            table_: table,
        })
    }

    #[inline(always)]
    pub fn with_parameter_prefix<R>(
        &self,
        scope: &'g Scope,
        parameters: &'g Scope,
        count: u32,
        body: impl FnOnce() -> R,
    ) -> R {
        self.parameter_prefix_.with_frame(
            ParameterPrefixEntry {
                scope,
                parameters,
                count,
            },
            body,
        )
    }

    #[inline(always)]
    pub(super) fn key_of_id(scope: &Scope, name_id: u32) -> u64 {
        ((scope.id as u64).wrapping_add(1) << 32) | name_id as u64
    }

    #[inline(always)]
    pub(super) fn key_of(scope: &Scope, name: &Identifier) -> u64 {
        Self::key_of_id(scope, name.id())
    }

    #[inline(never)]
    fn grow(&self) -> Result<(), BadAlloc> {
        self.table_.grow::<MixKey64>()
    }

    pub fn reserve(&self, names: u32) -> Result<(), BadAlloc> {
        while self.table_.slots_len() < names as usize * 2 {
            crate::compat::cpp_try!(self.grow());
        }
        self.table_.reserve_entries(names as usize)
    }

    #[inline(always)]
    fn insert_entry_ref(
        &self,
        scope: &Scope,
        name: &Identifier,
        name_id: u32,
        initial: NameEntry<'g>,
    ) -> Result<(EntryRef<'_, NameEntry<'g>>, bool), BadAlloc> {
        let bit = NameBit(name);
        let bits = scope.name_bits.get();
        if bits & bit == 0 {
            scope.name_bits.set(bits | bit);
        }
        let key = Self::key_of_id(scope, name_id);
        let (eref, inserted) = crate::compat::cpp_try!(self.table_.get_or_insert_ref::<MixKey64>(
            key,
            self.count_.get(),
            initial,
        ));
        if inserted {
            self.count_.set(self.count_.get().wrapping_add(1));
        }
        Ok((eref, inserted))
    }

    #[inline]
    fn entry_ref(
        &self,
        scope: &Scope,
        name: &Identifier,
    ) -> Result<EntryRef<'_, NameEntry<'g>>, BadAlloc> {
        Ok(crate::compat::cpp_try!(self.insert_entry_ref(
            scope,
            name,
            name.id(),
            NameEntry::null(),
        ))
        .0)
    }

    #[inline]
    pub fn entry(&self, scope: &Scope, name: &Identifier) -> Result<u32, BadAlloc> {
        Ok(crate::compat::cpp_try!(self.entry_ref(scope, name)).index())
    }

    #[inline(always)]
    pub fn entry_at(&self, index: u32) -> NameEntry<'g> {
        self.table_.at(index)
    }

    #[inline(always)]
    pub fn set_entry_value(&self, index: u32, binding: Option<ArenaNode<'g, Binding>>) {
        let mut entry = self.table_.at(index);
        entry.value = binding;
        self.table_.set_at(index, entry);
    }

    #[inline(always)]
    pub fn find_index(&self, scope: &Scope, name: &Identifier) -> Option<u32> {
        if scope.name_bits.get() & NameBit(name) == 0 {
            return None;
        }
        self.table_
            .find_index::<MixKey64>(Self::key_of(scope, name))
    }

    #[inline]
    pub fn find(&self, scope: &Scope, name: &Identifier) -> Option<NameEntry<'g>> {
        if scope.name_bits.get() & NameBit(name) == 0 {
            return None;
        }
        self.table_.find::<MixKey64>(Self::key_of(scope, name))
    }

    pub fn declare(
        &self,
        scope: &'g Scope,
        binding: ArenaNode<'g, Binding>,
    ) -> Result<(), BadAlloc> {
        self.declare_with_tag_policy(scope, binding, false)
    }

    #[cold]
    #[inline(never)]
    fn grow_member_names(&self, id: u32) -> Result<(), BadAlloc> {
        self.member_names_
            .resize(
                (id.wrapping_add(1) as usize).max(self.member_names_.len() * 2),
                false,
            )
            .map_err(bit_allocation)
    }

    #[inline(never)]
    pub fn declare_with_tag_policy(
        &self,
        scope: &'g Scope,
        binding: ArenaNode<'g, Binding>,
        tag_only: bool,
    ) -> Result<(), BadAlloc> {
        let binding_ref = binding.as_ref();
        let name = binding_ref.name.borrow().must();
        let name_id = name.id();
        if scope.kind == ScopeKind::Class {
            if name_id as usize >= self.member_names_.len() {
                crate::compat::cpp_try!(self.grow_member_names(name_id));
            }
            self.member_names_.set_bit(name_id as usize, true);
            crate::compat::cpp_try!(self.invalidate_members(scope, name));
        }
        let kind = binding_ref.kind;
        let is_type_kind = matches!(
            kind,
            BindingKind::Type
                | BindingKind::TypeAlias
                | BindingKind::Namespace
                | BindingKind::NamespaceAlias
        );
        let is_tag = kind == BindingKind::Type
            && binding_ref.entity.get().is_some_and(|entity| {
                entity.kind() == EntityKind::Class || entity.kind() == EntityKind::Enum
            });
        let initial = if is_type_kind {
            NameEntry {
                r#type: if !tag_only { Some(binding) } else { None },
                tag: if is_tag { Some(binding) } else { None },
                value: None,
                functions: None,
            }
        } else {
            NameEntry {
                r#type: None,
                tag: None,
                value: Some(binding),
                functions: None,
            }
        };
        let (entry_ref, inserted) =
            crate::compat::cpp_try!(self.insert_entry_ref(scope, name, name_id, initial));
        if inserted {
            if kind != BindingKind::Function {
                return Ok(());
            }
            return self.declare_function(scope, name_id, binding, entry_ref);
        }
        if is_type_kind {
            let entry = entry_ref.get();
            let previous = entry.r#type;
            let prev_tag = entry.tag;
            KeepOrdinal(binding_ref, previous.map(ArenaNode::as_ref));
            if let Some(previous) = previous
                && previous.kind != kind
                && (previous.kind == BindingKind::TypeAlias || kind == BindingKind::TypeAlias)
                && scope.kind == ScopeKind::Namespace
                && !previous.invisible()
                && previous.ordinal.get() < binding_ref.ordinal.get()
                && DesignateOne(previous.as_ref(), binding_ref)
            {
                binding_ref.ordinal.set(previous.ordinal.get());
            }
            KeepOrdinal(binding_ref, prev_tag.map(ArenaNode::as_ref));
            let set_type = !tag_only && (!binding_ref.invisible() || previous.is_none());
            let set_tag = is_tag && (!binding_ref.invisible() || prev_tag.is_none());
            if set_type || set_tag {
                let mut entry = entry_ref.get();
                if set_type {
                    entry.r#type = Some(binding);
                }
                if set_tag {
                    entry.tag = Some(binding);
                }
                entry_ref.set(entry);
            }
            return Ok(());
        }
        if kind != BindingKind::Function {
            let prev_value = entry_ref.get().value;
            KeepOrdinal(binding_ref, prev_value.map(ArenaNode::as_ref));
            if !binding_ref.invisible() || prev_value.is_none() {
                let mut entry = entry_ref.get();
                entry.value = Some(binding);
                entry_ref.set(entry);
            }
            return Ok(());
        }
        if !binding_ref.invisible() || entry_ref.get().value.is_none() {
            let mut entry = entry_ref.get();
            entry.value = Some(binding);
            entry_ref.set(entry);
        }
        self.declare_function(scope, name_id, binding, entry_ref)
    }

    #[inline(never)]
    fn declare_function(
        &self,
        scope: &'g Scope,
        name_id: u32,
        binding: ArenaNode<'g, Binding>,
        entry_ref: EntryRef<'_, NameEntry<'g>>,
    ) -> Result<(), BadAlloc> {
        let binding_ref = binding.as_ref();
        let function = binding
            .get_same_link(|b| &b.entity)
            .must()
            .cast::<FunctionEntity>();
        let function_ptr = function.as_ptr().cast_const();
        let owner_is_scope = ptr::eq(function.base.owner.ptr().cast_const(), scope);
        let templated = function.templated.get();
        let indexed_template = templated && owner_is_scope;
        let signature = function.signature.ptr();
        let mut target = OverloadTarget::None;
        let mut existing: Option<ArenaNode<'g, FunctionList>> = None;
        let mut shape: *const Type = ptr::null();
        if !templated {
            let slot_idx =
                crate::compat::cpp_try!(self.ensure_overload_slot(scope, name_id, signature));
            existing = self.overloads_.probe_window().copy_at(slot_idx).fourth;
            target = OverloadTarget::OverloadSlot(slot_idx);
        } else if indexed_template {
            shape = function
                .templ
                .get()
                .and_then(|t| t.head.get())
                .must()
                .shape
                .ptr();
            let key = TemplateOverloadKey {
                scope,
                name_id,
                r#type: signature,
                shape,
            };
            if let Some(found) = self.template_overloads_.find(&key) {
                existing = Some(found);
                target = OverloadTarget::TemplateOverload;
            }
        }
        let matched = if let Some(node) = existing {
            let existing_binding = node.as_ref().binding.get().must();
            if existing_binding.entity.ptr().cast_const() == function_ptr.cast::<Entity>() {
                Some((node, existing_binding))
            } else if owner_is_scope {
                let key = TemplateOverloadKey {
                    scope,
                    name_id,
                    r#type: signature,
                    shape,
                };
                let variant = crate::compat::cpp_try!(self.overload_variant(&key, function_ptr));
                target = OverloadTarget::Variant(variant);
                variant.as_ref().node.get().and_then(|vnode| {
                    let vbinding = vnode.as_ref().binding.get().must();
                    (vbinding.entity.ptr().cast_const() == function_ptr.cast::<Entity>())
                        .then_some((vnode, vbinding))
                })
            } else {
                None
            }
        } else {
            None
        };
        if let Some((node, existing_binding)) = matched {
            if binding_ref.invisible() {
                return Ok(());
            }
            if existing_binding.invisible() {
                node.set_same_link(|n| &n.binding, Some(binding));
                self.prepend_function(entry_ref, node, scope);
                return Ok(());
            }
            KeepOrdinal(binding_ref, Some(existing_binding));
            node.set_same_link(|n| &n.binding, Some(binding));
            return Ok(());
        }
        let node = crate::compat::cpp_try!(self.new_function_node(scope, binding, owner_is_scope));
        if !binding_ref.invisible() {
            self.prepend_function(entry_ref, node, scope);
        }
        match target {
            OverloadTarget::OverloadSlot(slot_idx) => {
                let slots = self.overloads_.probe_window();
                let mut row = slots.copy_at(slot_idx);
                row.fourth = Some(node);
                slots.set_at(slot_idx, row);
            }
            OverloadTarget::TemplateOverload => {
                let key = TemplateOverloadKey {
                    scope,
                    name_id,
                    r#type: signature,
                    shape,
                };
                crate::compat::cpp_try!(self.template_overloads_.set(&key, &node));
            }
            OverloadTarget::Variant(variant) => {
                variant.as_ref().node.set(Some(node));
            }
            OverloadTarget::None => {
                if indexed_template {
                    let key = TemplateOverloadKey {
                        scope,
                        name_id,
                        r#type: signature,
                        shape,
                    };
                    crate::compat::cpp_try!(self.template_overloads_.insert(&key, &node));
                }
            }
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn find_imported_node(
        &self,
        scope: &Scope,
        node: ArenaNode<'g, FunctionList>,
    ) -> Option<ArenaNode<'g, ImportedFunction<'g>>> {
        let binding = node.binding.get()?;
        let name = binding.name.borrow()?;
        let key = ImportedFunctionKey {
            name: Self::key_of(scope, name),
            entity: binding.entity.ptr(),
        };
        let mut current = self.imported_functions_.find(&key).flatten();
        while let Some(imported) = current {
            if imported.base_node().as_ptr() == node.as_ptr() {
                return Some(imported);
            }
            current = imported.as_ref().extra.same_entity.get();
        }
        None
    }

    fn prepend_function(
        &self,
        entry_ref: EntryRef<'_, NameEntry<'g>>,
        node: ArenaNode<'g, FunctionList>,
        scope: &Scope,
    ) {
        let mut entry = entry_ref.get();
        let next = entry.functions;
        entry.functions = Some(node);
        entry_ref.set(entry);
        node.set_same_link(|n| &n.next, next);
        if scope.using_members()
            && let Some(next) = next
            && let Some(next_binding) = next.binding.get()
            && IsImportedFunction(scope, next_binding)
        {
            let next_imported = self.find_imported_node(scope, next).must();
            next_imported.as_ref().extra.previous.set(Some(node));
        }
    }

    #[cold]
    #[inline(never)]
    fn new_imported_function_node(
        &self,
        scope: &Scope,
        binding: ArenaNode<'g, Binding>,
    ) -> Result<ArenaNode<'g, FunctionList>, BadAlloc> {
        let key = ImportedFunctionKey {
            name: Self::key_of(scope, binding.as_ref().name.borrow().must()),
            entity: binding.entity.ptr(),
        };
        let earlier = self.imported_functions_.find(&key).flatten();
        let imported = crate::compat::cpp_try!(self.arena_.alloc_node(ExtendedRecord {
            base: FunctionList::new(SameArenaLink::null(), SameArenaLink::null()),
            extra: ImportedExtra {
                previous: Cell::new(None),
                same_entity: Cell::new(earlier),
            },
        }));
        let base = imported.base_node();
        base.set_same_link(|n| &n.binding, Some(binding));
        crate::compat::cpp_try!(self.imported_functions_.set(&key, &Some(imported)));
        Ok(base)
    }

    #[inline(always)]
    fn new_function_node(
        &self,
        scope: &Scope,
        binding: ArenaNode<'g, Binding>,
        owner_is_scope: bool,
    ) -> Result<ArenaNode<'g, FunctionList>, BadAlloc> {
        if scope.kind == ScopeKind::Class
            && !owner_is_scope
            && binding.as_ref().introduced_by_using()
        {
            return self.new_imported_function_node(scope, binding);
        }
        let node = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
            SameArenaLink::null(),
            SameArenaLink::null(),
        )));
        node.set_same_link(|n| &n.binding, Some(binding));
        Ok(node)
    }

    pub fn imported_function(&self, scope: &'g Scope, binding: &'g Binding) -> bool {
        let function = binding.entity.get_as::<FunctionEntity>().must();
        let name = binding.name.borrow().must();
        if ptr::eq(function.base.owner.ptr().cast_const(), scope) {
            let shape = if function.templated.get() {
                function
                    .templ
                    .get()
                    .and_then(|t| t.head.get())
                    .map_or(ptr::null(), |h| h.shape.ptr())
            } else {
                ptr::null()
            };
            let node = self.overload(scope, name, function.signature.ptr(), shape);
            return node.is_some_and(|node| {
                let b = node.binding.get().must();
                ptr::eq(
                    b.entity.ptr().cast_const(),
                    ptr::from_ref(function).cast::<Entity>(),
                ) && b.introduced_by_using()
            });
        }
        let found = self.imported_functions_.find(&ImportedFunctionKey {
            name: Self::key_of(scope, name),
            entity: binding.entity.ptr(),
        });
        found.flatten().is_some()
    }

    #[cold]
    #[inline(never)]
    fn overload_variant(
        &self,
        key: &TemplateOverloadKey<'g>,
        function: *const FunctionEntity,
    ) -> Result<ArenaNode<'g, OverloadVariant<'g>>, BadAlloc> {
        if let Some(earlier) = self.variants_by_entity_.find(&function) {
            return Ok(earlier);
        }
        let head = self.overload_variants_.find(key);
        let variant = crate::compat::cpp_try!(self.arena_.alloc_node(OverloadVariant {
            node: Cell::new(None),
            next: Cell::new(head),
        }));
        crate::compat::cpp_try!(self.overload_variants_.set(key, &variant));
        crate::compat::cpp_try!(self.variants_by_entity_.insert(&function, &variant));
        Ok(variant)
    }

    pub fn overload_variants(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        signature: *const Type,
        shape: *const Type,
    ) -> Option<ArenaNode<'g, OverloadVariant<'g>>> {
        let key = TemplateOverloadKey::new(scope, name, signature, shape);
        self.overload_variants_.find(&key)
    }

    #[inline(never)]
    pub fn befriend(
        &self,
        befriending: &Scope,
        binding: ArenaNode<'g, Binding>,
    ) -> Result<(), BadAlloc> {
        let node = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
            SameArenaLink::null(),
            SameArenaLink::null(),
        )));
        let key = Self::key_of(befriending, binding.as_ref().name.borrow().must());
        let head = self.friends_.find(&key);
        node.set_same_link(|n| &n.binding, Some(binding));
        node.set_same_link(|n| &n.next, head);
        crate::compat::cpp_try!(self.friends_.set(&key, &node));
        Ok(())
    }

    pub fn friends(
        &self,
        befriending: &Scope,
        name: &Identifier,
    ) -> Option<ArenaNode<'g, FunctionList>> {
        let key = Self::key_of(befriending, name);
        self.friends_.find(&key)
    }

    #[inline(never)]
    pub fn remove_function(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        function: GraphRef<'g, Entity>,
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.invalidate_members(scope, name));
        let entry_ref = crate::compat::cpp_try!(self.entry_ref(scope, name));
        let key = ImportedFunctionKey {
            name: Self::key_of(scope, name),
            entity: function.as_ptr(),
        };
        if let Some(removed) = self.imported_functions_.find(&key).flatten() {
            let same_entity = removed.as_ref().extra.same_entity.get();
            crate::compat::cpp_try!(self.imported_functions_.set(&key, &same_entity));
            let previous = removed.as_ref().extra.previous.get();
            let next = removed.base_node().get_same_link(|n| &n.next);
            if let Some(previous) = previous {
                previous.set_same_link(|n| &n.next, next);
            } else {
                let mut entry = entry_ref.get();
                entry.functions = next;
                entry_ref.set(entry);
            }
            if let Some(next) = next
                && let Some(next_binding) = next.binding.get()
                && IsImportedFunction(scope, next_binding)
            {
                let next_imported = self.find_imported_node(scope, next).must();
                next_imported.as_ref().extra.previous.set(previous);
            }
        }
        let mut entry = entry_ref.get();
        if entry
            .value
            .is_some_and(|v| v.entity.ptr().cast_const() == function.as_ptr().cast_const())
        {
            entry.value = entry
                .functions
                .and_then(|f| f.get_same_link(|n| &n.binding));
            entry_ref.set(entry);
        }
        let removed = function.cast::<FunctionEntity>();
        let slot = if removed.templated.get() {
            None
        } else {
            self.find_overload_slot(scope, name, removed.signature.ptr())
        };
        if let Some(slot_idx) = slot {
            let slots = self.overloads_.probe_window();
            let mut row = slots.copy_at(slot_idx);
            if let Some(node) = row.fourth
                && node.binding.get().must().entity.ptr().cast_const()
                    == function.as_ptr().cast_const()
            {
                row.fourth = None;
                slots.set_at(slot_idx, row);
            }
        }
        Ok(())
    }

    #[inline(never)]
    fn find_overload_slot(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        signature: *const Type,
    ) -> Option<usize> {
        let slots = self.overloads_.probe_window();
        let mask = self.overloads_.mask() as u64;
        let name_id = name.id();
        let mut index =
            Mix64(Self::key_of_id(scope, name_id) ^ Mix64(signature.addr() as u64)) & mask;
        loop {
            let row = slots.copy_at(index as usize);
            let row_scope = row.first?;
            if ptr::eq(row_scope, scope) && row.second == name_id && row.third == signature {
                return Some(index as usize);
            }
            index = index.wrapping_add(1) & mask;
        }
    }

    #[inline(never)]
    fn ensure_overload_slot(
        &self,
        scope: &'g Scope,
        name_id: u32,
        signature: *const Type,
    ) -> Result<usize, BadAlloc> {
        if self.overload_count_.get().wrapping_add(1).wrapping_mul(2) as usize
            > self.overloads_.len()
        {
            let new_len = self.overloads_.len() * 2;
            let count = crate::compat::cpp_try!(self.overloads_.grow_rehash(new_len, |slot| {
                let slot_scope = slot.first.must();
                Mix64(Self::key_of_id(slot_scope, slot.second) ^ Mix64(slot.third.addr() as u64))
                    as usize
            }));
            self.overload_count_.set(count);
        }
        let slots = self.overloads_.probe_window();
        let mask = self.overloads_.mask() as u64;
        let mut index =
            Mix64(Self::key_of_id(scope, name_id) ^ Mix64(signature.addr() as u64)) & mask;
        loop {
            let row = slots.copy_at(index as usize);
            let Some(row_scope) = row.first else {
                break;
            };
            if ptr::eq(row_scope, scope) && row.second == name_id && row.third == signature {
                return Ok(index as usize);
            }
            index = index.wrapping_add(1) & mask;
        }
        self.overload_count_
            .set(self.overload_count_.get().wrapping_add(1));
        slots.set_at(
            index as usize,
            QuadSlot::new(Some(scope), name_id, signature, None),
        );
        Ok(index as usize)
    }

    #[inline(never)]
    pub fn overload(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        signature: *const Type,
        shape: *const Type,
    ) -> Option<ArenaNode<'g, FunctionList>> {
        if !shape.is_null() {
            let key = TemplateOverloadKey::new(scope, name, signature, shape);
            return self.template_overloads_.find(&key);
        }
        let slots = self.overloads_.probe_window();
        let mask = self.overloads_.mask() as u64;
        let name_id = name.id();
        let mut index =
            Mix64(Self::key_of_id(scope, name_id) ^ Mix64(signature.addr() as u64)) & mask;
        loop {
            let row = slots.copy_at(index as usize);
            let row_scope = row.first?;
            if ptr::eq(row_scope, scope) && row.second == name_id && row.third == signature {
                return row.fourth;
            }
            index = index.wrapping_add(1) & mask;
        }
    }

    #[cold]
    #[inline(never)]
    fn default_parameter_lookup(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> LookupResult<'g> {
        let mut result = LookupResult::default();
        let entry = self.find(self.default_parameter_root(scope), name);
        if filter == LookupFilter::Ordinary
            && let Some(entry) = entry
            && let Some(value) = entry.value
            && let Some(last_binding) = scope.last_binding.get()
            && value.ordinal.get() <= last_binding.ordinal.get()
        {
            result.binding = Some(value);
        }
        result
    }

    #[inline(always)]
    pub fn own(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        if scope.default_parameters() {
            return Ok(self.default_parameter_lookup(scope, name, filter));
        }
        self.own_declarations(scope, name, filter)
    }

    #[inline(always)]
    fn select_entry_pair_unlimited(
        entry: NameEntry<'g>,
        filter: LookupFilter,
    ) -> (
        Option<ArenaNode<'g, Binding>>,
        Option<ArenaNode<'g, FunctionList>>,
    ) {
        if filter == LookupFilter::Ordinary {
            if let Some(value) = Visible(entry.value) {
                let functions = if value.kind == BindingKind::Function {
                    entry.functions
                } else {
                    None
                };
                return (Some(value), functions);
            }
            return (Visible(entry.r#type), None);
        }
        if filter == LookupFilter::Prefix {
            return (Visible(entry.r#type), None);
        }
        if filter == LookupFilter::Elaborated {
            let tag = Visible(entry.tag);
            if tag.is_some() {
                return (tag, None);
            }
            if let Some(r#type) = Visible(entry.r#type)
                && !IsNamespaceBinding(r#type.as_ref())
            {
                return (Some(r#type), None);
            }
            return (None, None);
        }
        if filter == LookupFilter::Namespace
            && let Some(r#type) = Visible(entry.r#type)
            && IsNamespaceBinding(r#type.as_ref())
        {
            return (Some(r#type), None);
        }
        (None, None)
    }

    #[inline(always)]
    fn own_declarations_unlimited(
        &self,
        scope: &Scope,
        name_bit: u64,
        name_id: u32,
        filter: LookupFilter,
    ) -> LookupResult<'g> {
        if scope.name_bits.get() & name_bit == 0 {
            return LookupResult::default();
        }
        let Some(entry) = self
            .table_
            .find::<MixKey64>(Self::key_of_id(scope, name_id))
        else {
            return LookupResult::default();
        };
        let (binding, functions) = Self::select_entry_pair_unlimited(entry, filter);
        LookupResult {
            binding,
            functions,
            ..LookupResult::default()
        }
    }

    #[inline(always)]
    fn own_declarations_pair(
        &self,
        scope: &Scope,
        name_bit: u64,
        name_id: u32,
        limit: u32,
        filter: LookupFilter,
    ) -> Result<LookupCandidates<'g>, BadAlloc> {
        if scope.name_bits.get() & name_bit == 0 {
            return Ok((None, None));
        }
        let Some((entry_idx, entry)) = self
            .table_
            .find_entry::<MixKey64>(Self::key_of_id(scope, name_id))
        else {
            return Ok((None, None));
        };
        if limit != Self::kNoLimit && scope.kind == ScopeKind::Namespace {
            return self.limited(entry_idx, entry, limit, filter);
        }
        Ok(Self::select_entry_pair_unlimited(entry, filter))
    }

    #[inline(always)]
    fn own_declarations_with(
        &self,
        scope: &Scope,
        name_bit: u64,
        name_id: u32,
        limit: u32,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let (binding, functions) = crate::compat::cpp_try!(
            self.own_declarations_pair(scope, name_bit, name_id, limit, filter)
        );
        Ok(LookupResult {
            binding,
            functions,
            ..LookupResult::default()
        })
    }

    #[inline(always)]
    fn own_declarations(
        &self,
        scope: &Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        self.own_declarations_with(scope, NameBit(name), name.id(), self.limit_.get(), filter)
    }

    pub fn declared(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        if scope.default_parameters() {
            return Ok(self.default_parameter_lookup(scope, name, filter));
        }
        Ok(self.own_declarations_unlimited(scope, NameBit(name), name.id(), filter))
    }

    pub fn designates_one(a: &Binding, b: &Binding) -> bool {
        DesignateOne(a, b)
    }

    #[inline(never)]
    pub fn functions(
        &self,
        entry_index: u32,
    ) -> Result<Option<ArenaNode<'g, FunctionList>>, BadAlloc> {
        let head = self.table_.at(entry_index).functions;
        let limit = self.limit_.get();
        if limit == Self::kNoLimit {
            return Ok(head);
        }
        let Some(first) = head else {
            return Ok(None);
        };
        if first.binding.get().must().ordinal.get() <= limit {
            Ok(Some(first))
        } else {
            self.declared_by_limit(entry_index, first)
        }
    }

    #[cold]
    #[inline(never)]
    fn declared_by_limit(
        &self,
        entry_index: u32,
        head: ArenaNode<'g, FunctionList>,
    ) -> Result<Option<ArenaNode<'g, FunctionList>>, BadAlloc> {
        let limit = self.limit_.get();
        let mut functions = Some(head);
        for _ in 0..8 {
            match functions {
                None => return Ok(None),
                Some(node) if node.binding.get().must().ordinal.get() <= limit => {
                    return Ok(Some(node));
                }
                Some(node) => functions = node.get_same_link(|n| &n.next),
            }
        }
        let mut checkpoints = match self.checkpoints_.find(&entry_index) {
            Some(existing) => existing,
            None => {
                let empty = ArenaGrowBuf::empty();
                crate::compat::cpp_try!(self.checkpoints_.insert(&entry_index, &empty));
                empty
            }
        };
        let newest = checkpoints.last();
        struct RestoreVec<'a, T: Copy> {
            slot: &'a MemberSlotCell<Vec<T>>,
            vec: Vec<T>,
        }
        impl<T: Copy> Drop for RestoreVec<'_, T> {
            fn drop(&mut self) {
                self.slot.swap(&mut self.vec);
            }
        }
        let mut newer = Vec::new();
        self.newer_.swap(&mut newer);
        let mut guard = RestoreVec {
            slot: &self.newer_,
            vec: newer,
        };
        guard.vec.clear();
        let mut node = Some(head);
        while node != newest {
            let current = node.must();
            crate::compat::cpp_try!(vector::push(&mut guard.vec, current));
            node = current.get_same_link(|n| &n.next);
        }
        guard.vec.reverse();
        crate::compat::cpp_try!(checkpoints.append_in(self.arena_, &guard.vec));
        drop(guard);
        crate::compat::cpp_try!(self.checkpoints_.set(&entry_index, &checkpoints));
        // std::upper_bound's original half-interval algorithm.
        let nodes = checkpoints.as_slice();
        let mut first = 0usize;
        let mut count = nodes.len();
        while count > 0 {
            let step = count / 2;
            let it = first + step;
            if limit < nodes[it].get().binding.get().must().ordinal.get() {
                count = step;
            } else {
                first = it + 1;
                count -= step + 1;
            }
        }
        Ok(if first != 0 {
            Some(nodes[first - 1].get())
        } else {
            None
        })
    }

    #[inline(always)]
    fn limited(
        &self,
        entry_index: u32,
        entry: NameEntry<'g>,
        limit: u32,
        filter: LookupFilter,
    ) -> Result<LookupCandidates<'g>, BadAlloc> {
        counter_increment!(self.limited_lookups_);
        if filter == LookupFilter::Ordinary {
            let mut value = Visible(entry.value);
            if value.is_some_and(|v| v.kind == BindingKind::Function) {
                if let Some(first) = entry.functions {
                    if let Some(first_binding) = first.get_same_link(|f| &f.binding)
                        && first_binding.ordinal.get() <= limit
                    {
                        return Ok((Some(first_binding), Some(first)));
                    }
                    let functions =
                        crate::compat::cpp_try!(self.declared_by_limit(entry_index, first));
                    if let Some(functions) = functions {
                        return Ok((functions.get_same_link(|f| &f.binding), Some(functions)));
                    }
                }
                value = None;
            }
            if value.is_some_and(|v| v.ordinal.get() <= limit) {
                return Ok((value, None));
            }
            if let Some(r#type) = Visible(entry.r#type)
                && r#type.ordinal.get() <= limit
            {
                return Ok((Some(r#type), None));
            }
            return Ok((None, None));
        }
        if filter == LookupFilter::Prefix {
            if let Some(r#type) = Visible(entry.r#type)
                && r#type.ordinal.get() <= limit
            {
                return Ok((Some(r#type), None));
            }
            return Ok((None, None));
        }
        if filter == LookupFilter::Elaborated {
            let tag = Visible(entry.tag);
            if tag.is_some_and(|t| t.ordinal.get() <= limit) {
                return Ok((tag, None));
            }
            if let Some(r#type) = Visible(entry.r#type)
                && r#type.ordinal.get() <= limit
                && !IsNamespaceBinding(r#type.as_ref())
            {
                return Ok((Some(r#type), None));
            }
            return Ok((None, None));
        }
        if filter == LookupFilter::Namespace
            && let Some(r#type) = Visible(entry.r#type)
            && r#type.ordinal.get() <= limit
            && IsNamespaceBinding(r#type.as_ref())
        {
            return Ok((Some(r#type), None));
        }
        Ok((None, None))
    }

    #[inline(never)]
    fn merge(
        &self,
        result: &mut LookupResult<'g>,
        found: &LookupResult<'g>,
    ) -> Result<bool, BadAlloc> {
        let Some(found_binding) = found.binding else {
            return Ok(false);
        };
        let Some(result_binding) = result.binding else {
            *result = *found;
            return Ok(true);
        };
        if result_binding.kind == BindingKind::Function
            && found_binding.kind == BindingKind::Function
        {
            result.functions =
                crate::compat::cpp_try!(self.function_union(result.functions, found.functions));
            return Ok(true);
        }
        if result_binding.entity.ptr() == found_binding.entity.ptr()
            || DesignateOne(result_binding.as_ref(), found_binding.as_ref())
        {
            return Ok(true);
        }
        result.ambiguous = true;
        result.injected_template = false;
        Ok(true)
    }

    fn function_union(
        &self,
        first: Option<ArenaNode<'g, FunctionList>>,
        second: Option<ArenaNode<'g, FunctionList>>,
    ) -> Result<Option<ArenaNode<'g, FunctionList>>, BadAlloc> {
        if first.is_none() || first == second {
            return Ok(if second.is_some() { second } else { first });
        }
        let mut a = first;
        let mut b = second;
        while let (Some(na), Some(nb)) = (a, b) {
            a = na.get_same_link(|n| &n.next);
            b = nb.get_same_link(|n| &n.next);
        }
        let larger = if a.is_some() { first } else { second };
        let smaller = if larger == first { second } else { first };
        self.union_visit_
            .set(self.union_visit_.get().wrapping_add(1));
        let pending = self.union_visit_.get();
        self.union_visit_
            .set(self.union_visit_.get().wrapping_add(1));
        let present = self.union_visit_.get();
        let mut node = smaller;
        while let Some(cur) = node {
            cur.binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must()
                .set_lookup_mark(pending);
            node = cur.get_same_link(|n| &n.next);
        }
        node = larger;
        while let Some(cur) = node {
            let function = cur
                .binding
                .get()
                .must()
                .entity
                .get_as::<FunctionEntity>()
                .must();
            if function.lookup_mark() == pending {
                function.set_lookup_mark(present);
            }
            node = cur.get_same_link(|n| &n.next);
        }
        let mut head = larger;
        node = smaller;
        while let Some(cur) = node {
            let binding = cur.get_same_link(|n| &n.binding).must();
            let function = binding.entity.get_as::<FunctionEntity>().must();
            if function.lookup_mark() == pending {
                function.set_lookup_mark(present);
                let added = crate::compat::cpp_try!(self.arena_.alloc_node(FunctionList::new(
                    SameArenaLink::null(),
                    SameArenaLink::null(),
                )));
                added.set_same_link(|n| &n.binding, Some(binding));
                added.set_same_link(|n| &n.next, head);
                head = Some(added);
            }
            node = cur.get_same_link(|n| &n.next);
        }
        Ok(head)
    }

    fn derives_from(
        &self,
        derived: Option<&'g Scope>,
        base: Option<&'g Scope>,
    ) -> Result<bool, BadAlloc> {
        let (Some(derived), Some(base)) = (derived, base) else {
            return Ok(false);
        };
        self.base_visit_.set(self.base_visit_.get().wrapping_add(1));
        let visit = self.base_visit_.get();
        crate::compat::cpp_try!(self.base_stack_.assign(1, derived));
        while let Some(scope) = self.base_stack_.pop() {
            let Some(class) = scope.entity.get_as::<ClassEntity>() else {
                continue;
            };
            let mut candidate = class.bases.get();
            while let Some(c) = candidate {
                let candidate_scope = c.class().scope.get().must();
                if ptr::eq(candidate_scope, base) {
                    return Ok(true);
                }
                if candidate_scope.base_visit.get() != visit {
                    candidate_scope.base_visit.set(visit);
                    crate::compat::cpp_try!(self.base_stack_.push(candidate_scope));
                }
                candidate = c.next.get();
            }
        }
        Ok(false)
    }

    fn within_virtual_bases(
        &self,
        found: &LookupResult<'g>,
        cls: &'g Scope,
    ) -> Result<bool, BadAlloc> {
        if !found.shared {
            return Ok(false);
        }
        if found.virtual_base == kSeveralVirtualBases
            || cls.id.wrapping_add(1) == found.virtual_base
        {
            return Ok(true);
        }
        self.base_visit_.set(self.base_visit_.get().wrapping_add(1));
        let visit = self.base_visit_.get();
        crate::compat::cpp_try!(self.base_stack_.assign(1, cls));
        while let Some(scope) = self.base_stack_.pop() {
            let Some(class) = scope.entity.get_as::<ClassEntity>() else {
                continue;
            };
            let mut candidate = class.bases.get();
            while let Some(c) = candidate {
                let candidate_scope = c.class().scope.get().must();
                if c.is_virtual.get() && candidate_scope.id.wrapping_add(1) == found.virtual_base {
                    return Ok(true);
                }
                if candidate_scope.base_visit.get() != visit {
                    candidate_scope.base_visit.set(visit);
                    crate::compat::cpp_try!(self.base_stack_.push(candidate_scope));
                }
                candidate = c.next.get();
            }
        }
        Ok(false)
    }

    #[inline(always)]
    fn merge_base_fast(
        &self,
        result: &mut LookupResult<'g>,
        found: &LookupResult<'g>,
        base: &'g Scope,
        via_virtual: bool,
    ) -> Result<(), BadAlloc> {
        if found.binding.is_none() {
            return Ok(());
        }
        if result.binding.is_none() {
            let mut merged = *found;
            if via_virtual {
                if !merged.shared {
                    merged.virtual_base =
                        UnitedVirtualBase(merged.virtual_base, base.id.wrapping_add(1));
                }
                merged.shared = true;
            }
            *result = merged;
            return Ok(());
        }
        self.merge_base(result, found, base, via_virtual)
    }

    #[inline(never)]
    fn merge_base(
        &self,
        result: &mut LookupResult<'g>,
        found: &LookupResult<'g>,
        base: &'g Scope,
        via_virtual: bool,
    ) -> Result<(), BadAlloc> {
        let Some(found_binding) = found.binding else {
            return Ok(());
        };
        let shared = found.shared || via_virtual;
        let virtual_base = if via_virtual && !found.shared {
            UnitedVirtualBase(found.virtual_base, base.id.wrapping_add(1))
        } else {
            found.virtual_base
        };
        let Some(result_binding) = result.binding else {
            *result = *found;
            result.shared = shared;
            result.virtual_base = virtual_base;
            return Ok(());
        };
        if found_binding.entity.ptr() == result_binding.entity.ptr() {
            if found.ambiguous {
                result.injected_template =
                    (!result.ambiguous || result.injected_template) && found.injected_template;
            }
            result.ambiguous = result.ambiguous || found.ambiguous;
            result.shared = result.shared && shared;
            result.virtual_base = UnitedVirtualBase(result.virtual_base, virtual_base);
            result.redeclared =
                result.redeclared || found.redeclared || found_binding != result_binding;
            return Ok(());
        }
        let found_class = found_binding.as_ref().entity.get().must().owner.get();
        let result_class = result_binding.as_ref().entity.get().must().owner.get();
        let mut merged = *found;
        merged.shared = shared;
        merged.virtual_base = virtual_base;
        if result.shared
            && crate::compat::cpp_try!(self.derives_from(found_class, result_class))
            && crate::compat::cpp_try!(self.within_virtual_bases(result, found_class.must()))
        {
            *result = merged;
        } else if !shared
            || !crate::compat::cpp_try!(self.derives_from(result_class, found_class))
            || !crate::compat::cpp_try!(self.within_virtual_bases(&merged, result_class.must()))
        {
            let designated = DesignatedType(result_binding.as_ref());
            if !designated.is_null()
                && designated == DesignatedType(found_binding.as_ref())
                && !result.ambiguous
                && !found.ambiguous
            {
                result.shared = result.shared && shared;
                result.virtual_base = UnitedVirtualBase(result.virtual_base, virtual_base);
                return Ok(());
            }
            result.injected_template = (!result.ambiguous || result.injected_template)
                && SameTemplateInjectedNames(result_binding.as_ref(), found_binding.as_ref());
            result.ambiguous = true;
            result.shared = result.shared && shared;
            result.virtual_base = UnitedVirtualBase(result.virtual_base, virtual_base);
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn grow_cached_names(&self, id: u32) -> Result<(), BadAlloc> {
        self.cached_names_
            .resize(
                (id.wrapping_add(1) as usize).max(self.cached_names_.len() * 2),
                false,
            )
            .map_err(bit_allocation)
    }

    #[inline(never)]
    fn class_members(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
        unqualified: bool,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let name_bit = NameBit(name);
        let name_id = name.id();
        let result = self.own_declarations_unlimited(scope, name_bit, name_id, filter);
        if result.found() || !self.member_name(name_id) {
            return Ok(result);
        }
        let Some(class) = scope.entity.get_as::<ClassEntity>() else {
            return Ok(result);
        };
        self.class_members_inherited(scope, class, name, filter, unqualified)
    }

    #[inline(never)]
    fn class_members_inherited(
        &self,
        scope: &'g Scope,
        class: &'g ClassEntity,
        name: &Identifier,
        filter: LookupFilter,
        unqualified: bool,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let first_base = class.bases.get();
        if unqualified {
            let mut base = first_base;
            while let Some(b) = base {
                if b.dependent.get() {
                    return self.class_members_without_dependent_bases(scope, name, filter);
                }
                base = b.next.get();
            }
        }
        let name_bit = NameBit(name);
        let name_id = name.id();
        let root_complete = class.complete.get();
        if let Some(cached) =
            crate::compat::cpp_try!(self.cached_members(scope, root_complete, name_id, filter))
        {
            return Ok(cached);
        }
        let base_frame = self.frames_.len();
        crate::compat::cpp_try!(self.frames_.reserve_one());
        let mut frame = BaseFrame {
            scope,
            next: first_base,
            found: LookupResult::default(),
            via_virtual: false,
        };
        let mut frame_complete = root_complete;
        loop {
            while let Some(next_base) = frame.next {
                frame.next = next_base.next.get();
                let Some(base_class) = next_base.base.get() else {
                    continue;
                };
                let Some(base) = base_class.scope.get() else {
                    continue;
                };
                let via_virtual = next_base.is_virtual.get();
                let found = self.own_declarations_unlimited(base, name_bit, name_id, filter);
                if found.found() {
                    crate::compat::cpp_try!(self.merge_base_fast(
                        &mut frame.found,
                        &found,
                        base,
                        via_virtual,
                    ));
                    continue;
                }
                let base_complete = base_class.complete.get();
                if let Some(found) = crate::compat::cpp_try!(self.cached_members(
                    base,
                    base_complete,
                    name_id,
                    filter
                )) {
                    crate::compat::cpp_try!(self.merge_base_fast(
                        &mut frame.found,
                        &found,
                        base,
                        via_virtual,
                    ));
                    continue;
                }
                crate::compat::cpp_try!(self.frames_.push(frame));
                crate::compat::cpp_try!(self.frames_.reserve_one());
                frame = BaseFrame {
                    scope: base,
                    next: base_class.bases.get(),
                    found: LookupResult::default(),
                    via_virtual,
                };
                frame_complete = base_complete;
            }
            if frame_complete
                && (self.member_count_.get() as usize) < self.member_limit()
                && let Some(slot_idx) =
                    crate::compat::cpp_try!(self.member_slot(frame.scope, name_id, filter, true))
            {
                let slots = self.members_.probe_window();
                slots.set_at(
                    slot_idx,
                    QuadSlot::new(
                        Some(frame.scope),
                        name_id,
                        PairSlot::new(filter.0, self.member_epoch(name_id)),
                        lookup_result_to_row(frame.found),
                    ),
                );
                if name_id as usize >= self.cached_names_.len() {
                    crate::compat::cpp_try!(self.grow_cached_names(name_id));
                }
                self.cached_names_.set_bit(name_id as usize, true);
            }
            let done = frame;
            if self.frames_.len() == base_frame {
                return Ok(done.found);
            }
            let Some(parent) = self.frames_.pop() else {
                return Ok(done.found);
            };
            frame = parent;
            frame_complete = IsCompleteClass(frame.scope);
            crate::compat::cpp_try!(self.merge_base_fast(
                &mut frame.found,
                &done.found,
                done.scope,
                done.via_virtual,
            ));
        }
    }

    #[inline(never)]
    fn class_members_without_dependent_bases(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let mut result = LookupResult::default();
        let mut base = BasesOf(scope);
        while let Some(b) = base {
            if !b.dependent.get()
                && let Some(base_class) = b.base.get()
                && let Some(base_scope) = base_class.scope.get()
            {
                let found =
                    crate::compat::cpp_try!(self.class_members(base_scope, name, filter, false));
                crate::compat::cpp_try!(self.merge_base_fast(
                    &mut result,
                    &found,
                    base_scope,
                    b.is_virtual.get(),
                ));
            }
            base = b.next.get();
        }
        Ok(result)
    }

    #[inline(never)]
    fn member_slot(
        &self,
        scope: &'g Scope,
        name_id: u32,
        filter: LookupFilter,
        insert: bool,
    ) -> Result<Option<usize>, BadAlloc> {
        if insert
            && self.member_count_.get().wrapping_add(1).wrapping_mul(2) as usize
                > self.members_.len()
            && (self.member_count_.get() as usize) < self.member_limit()
        {
            let new_len = self.members_.len() * 2;
            let count = crate::compat::cpp_try!(self.members_.grow_rehash(new_len, |slot| {
                let slot_scope = slot.first.must();
                Mix64(
                    Self::key_of_id(slot_scope, slot.second)
                        .wrapping_mul(4)
                        .wrapping_add(slot.third.first as u64),
                ) as usize
            }));
            self.member_count_.set(count);
        }
        let slots = self.members_.probe_window();
        let mask = self.members_.mask() as u64;
        let mut index = Mix64(
            Self::key_of_id(scope, name_id)
                .wrapping_mul(4)
                .wrapping_add(filter.0 as u64),
        ) & mask;
        loop {
            let row = slots.copy_at(index as usize);
            let Some(row_scope) = row.first else {
                break;
            };
            if ptr::eq(row_scope, scope) && row.second == name_id && row.third.first == filter.0 {
                return Ok(Some(index as usize));
            }
            index = index.wrapping_add(1) & mask;
        }
        if !insert || self.member_count_.get() as usize >= self.member_limit() {
            return Ok(None);
        }
        self.member_count_
            .set(self.member_count_.get().wrapping_add(1));
        slots.set_at(
            index as usize,
            QuadSlot::new(
                Some(scope),
                name_id,
                PairSlot::new(filter.0, 0),
                lookup_result_to_row(LookupResult::default()),
            ),
        );
        Ok(Some(index as usize))
    }

    #[inline(always)]
    fn member_limit(&self) -> usize {
        (1usize << 16).max(self.count_.get() as usize * 4)
    }

    #[inline(always)]
    fn cached_members(
        &self,
        scope: &'g Scope,
        complete: bool,
        name_id: u32,
        filter: LookupFilter,
    ) -> Result<Option<LookupResult<'g>>, BadAlloc> {
        if !complete
            || name_id as usize >= self.cached_names_.len()
            || !self.cached_names_.get_bit(name_id as usize)
        {
            return Ok(None);
        }
        let Some(slot_idx) =
            crate::compat::cpp_try!(self.member_slot(scope, name_id, filter, false))
        else {
            return Ok(None);
        };
        let row = self.members_.probe_window().copy_at(slot_idx);
        if row.third.second == self.member_epoch(name_id) {
            Ok(Some(lookup_result_from_row(row.fourth)))
        } else {
            Ok(None)
        }
    }

    #[inline(always)]
    fn member_name(&self, name_id: u32) -> bool {
        (name_id as usize) < self.member_names_.len()
            && self.member_names_.get_bit(name_id as usize)
    }

    #[inline(always)]
    fn member_epoch(&self, name_id: u32) -> u32 {
        if (name_id as usize) < self.member_epochs_.len() {
            self.member_epochs_.at(name_id as usize)
        } else {
            0
        }
    }

    #[cold]
    #[inline(never)]
    fn invalidate_complete_class_member(&self, name: &Identifier) -> Result<(), BadAlloc> {
        let id = name.id() as usize;
        if id >= self.member_epochs_.len() {
            let size = (name.id().wrapping_add(1) as usize).max(self.member_epochs_.len() * 2);
            crate::compat::cpp_try!(self.member_epochs_.resize(size, 0));
        }
        self.member_epochs_
            .set_at(id, self.member_epochs_.at(id).wrapping_add(1));
        Ok(())
    }

    #[inline(always)]
    fn invalidate_members(&self, scope: &Scope, name: &Identifier) -> Result<(), BadAlloc> {
        if IsCompleteClass(scope) {
            return self.invalidate_complete_class_member(name);
        }
        Ok(())
    }

    pub fn common_namespace(a: &'g Scope, b: &'g Scope) -> &'g Scope {
        let mut a = NearestNamespace(Some(a)).must();
        let mut b = NearestNamespace(Some(b)).must();
        let mut depth_a = Depth(a);
        let mut depth_b = Depth(b);
        while depth_a > depth_b {
            a = a.parent.get().must();
            depth_a -= 1;
        }
        while depth_b > depth_a {
            b = b.parent.get().must();
            depth_b -= 1;
        }
        while !ptr::eq(a, b) {
            a = a.parent.get().must();
            b = b.parent.get().must();
        }
        a
    }

    #[inline(always)]
    fn directives(&self, scope: &'g Scope, limit: u32) -> Option<&'g NamespaceList> {
        let mut directive = scope.directives.get()?;
        if limit != Self::kNoLimit && scope.kind == ScopeKind::Namespace {
            while directive.ordinal.get() > limit {
                directive = directive.next.get()?;
            }
        }
        Some(directive)
    }

    #[inline(never)]
    fn nominate(
        &self,
        origin: &'g Scope,
        nominated: &'g Scope,
        visit: u32,
        limit: u32,
    ) -> Result<(), BadAlloc> {
        self.frontier_.clear();
        crate::compat::cpp_try!(self.frontier_.push(nominated));
        let mut origin_ns: Option<(&'g Scope, u32)> = None;
        while let Some(scope) = self.frontier_.pop() {
            if scope.visit.get() == visit {
                continue;
            }
            scope.visit.set(visit);
            let (orig_scope, orig_depth) = match origin_ns {
                Some(pair) => pair,
                None => {
                    let ns = NearestNamespace(Some(origin)).must();
                    let pair = (ns, Depth(ns));
                    origin_ns = Some(pair);
                    pair
                }
            };
            let mut a = orig_scope;
            let mut b = NearestNamespace(Some(scope)).must();
            let mut depth_a = orig_depth;
            let mut depth_b = Depth(b);
            while depth_a > depth_b {
                a = a.parent.get().must();
                depth_a -= 1;
            }
            while depth_b > depth_a {
                b = b.parent.get().must();
                depth_b -= 1;
            }
            while !ptr::eq(a, b) {
                a = a.parent.get().must();
                b = b.parent.get().must();
                depth_a -= 1;
            }
            crate::compat::cpp_try!(self.pending_.push_max_heap(scope, depth_a));
            let mut directive = self.directives(scope, limit);
            while let Some(d) = directive {
                crate::compat::cpp_try!(self.frontier_.push(d.scope.get().must()));
                directive = d.next.get();
            }
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn parameter_hidden(&self, scope: &Scope, name: &Identifier) -> bool {
        self.parameter_prefix_.any(|prefix| {
            if !ptr::eq(prefix.scope, scope) {
                return false;
            }
            let Some(entry) = self.find(prefix.parameters, name) else {
                return false;
            };
            let Some(binding) = entry.value.or(entry.r#type) else {
                return false;
            };
            binding
                .entity
                .get_as::<TemplateParameterEntity>()
                .is_some_and(|param| u32::from(param.index.get()) >= prefix.count)
        })
    }

    pub fn c_tag(&self, scope: &Scope, name: &Identifier) -> Option<ArenaNode<'g, Binding>> {
        let mut current = Some(scope);
        while let Some(s) = current {
            if let Some(entry) = self.find(s, name)
                && entry.tag.is_some()
            {
                return entry.tag;
            }
            current = s.parent.get();
        }
        None
    }

    #[inline(always)]
    fn finish_unqualified(&self, current: &'g Scope, result: LookupResult<'g>) -> LookupResult<'g> {
        if let Some(binding) = result.binding {
            if (current.kind == ScopeKind::TemplateParameters
                && binding.kind != BindingKind::Enumerator)
                || binding.dependent()
                || (current.kind == ScopeKind::Class && DependentClassScope(Some(current)))
            {
                self.dependent_uses_
                    .set(self.dependent_uses_.get().wrapping_add(1));
            }
            if (current.kind == ScopeKind::TemplateParameters
                && binding.kind == BindingKind::Enumerator)
                || binding.value_dependent()
            {
                self.value_parameter_uses_
                    .set(self.value_parameter_uses_.get().wrapping_add(1));
            }
        }
        result
    }

    #[inline(never)]
    fn nominate_directives(
        &self,
        current: &'g Scope,
        mut directive: &'g NamespaceList,
        visit: u32,
        limit: u32,
    ) -> Result<(), BadAlloc> {
        loop {
            crate::compat::cpp_try!(self.nominate(
                current,
                directive.scope.get().must(),
                visit,
                limit,
            ));
            let Some(next) = directive.next.get() else {
                return Ok(());
            };
            directive = next;
        }
    }

    #[inline(never)]
    fn merge_pending(
        &self,
        depth: u32,
        binding: Option<ArenaNode<'g, Binding>>,
        functions: Option<ArenaNode<'g, FunctionList>>,
        (name_bit, name_id): (u64, u32),
        limit: u32,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let mut result = LookupResult {
            binding,
            functions,
            ..LookupResult::default()
        };
        let declared_here = binding;
        while let Some(item) = self.pending_.pop_max_heap() {
            let nominated = item.value;
            let (found_binding, found_functions) = crate::compat::cpp_try!(
                self.own_declarations_pair(nominated, name_bit, name_id, limit, filter)
            );
            if let Some(found_binding) = found_binding {
                if let Some(declared_here) = declared_here
                    && Converges(declared_here.as_ref(), found_binding.as_ref())
                {
                    // Converging typedef in both scopes is not ambiguous.
                } else {
                    let found = LookupResult {
                        binding: Some(found_binding),
                        functions: found_functions,
                        ..LookupResult::default()
                    };
                    if result.binding.is_none() {
                        result = found;
                    } else {
                        crate::compat::cpp_try!(self.merge(&mut result, &found));
                    }
                }
            }
            if self.pending_.top_key() != Some(depth) {
                break;
            }
        }
        Ok(result)
    }

    #[inline(never)]
    pub fn unqualified(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        counter_increment!(self.lookups_);
        let visit = self.visit_.get().wrapping_add(1);
        self.visit_.set(visit);
        self.pending_.clear();
        let name_bit = NameBit(name);
        let name_id = name.id();
        let limit = self.limit_.get();
        let c_source = self.c_source_.get();
        let mut has_pending = false;
        let mut bridged = false;
        let mut outside = false;
        let mut concrete_members = false;
        let mut current_opt = Some(scope);
        while let Some(current) = current_opt {
            if current.kind == ScopeKind::TemplateParameters {
                concrete_members = concrete_members || current.concrete_members();
                if outside
                    || (!self.parameter_prefix_.is_empty() && self.parameter_hidden(current, name))
                {
                    current_opt = current.parent.get();
                    continue;
                }
                bridged = bridged || current.bridge();
            } else {
                outside = bridged;
            }
            if c_source && current.kind == ScopeKind::Class {
                current_opt = current.parent.get();
                continue;
            }
            let (binding, functions) =
                if current.kind == ScopeKind::Function && current.default_parameters() {
                    let result = self.default_parameter_lookup(current, name, filter);
                    if !result.found() {
                        current_opt = self.default_parameter_root(current).parent.get();
                        continue;
                    }
                    if let Some(d) = self.directives(current, limit) {
                        crate::compat::cpp_try!(self.nominate_directives(current, d, visit, limit));
                    }
                    return Ok(self.finish_unqualified(current, result));
                } else {
                    crate::compat::cpp_try!(
                        self.own_declarations_pair(current, name_bit, name_id, limit, filter)
                    )
                };
            if binding.is_some() {
                if let Some(d) = self.directives(current, limit) {
                    has_pending = true;
                    crate::compat::cpp_try!(self.nominate_directives(current, d, visit, limit));
                }
                let result = if has_pending
                    && current.kind == ScopeKind::Namespace
                    && let Some(top_key) = self.pending_.top_key()
                    && top_key == Depth(current)
                {
                    crate::compat::cpp_try!(self.merge_pending(
                        top_key,
                        binding,
                        functions,
                        (name_bit, name_id),
                        limit,
                        filter
                    ))
                } else {
                    LookupResult {
                        binding,
                        functions,
                        ..LookupResult::default()
                    }
                };
                return Ok(self.finish_unqualified(current, result));
            }
            if current.kind == ScopeKind::Class
                && self.member_name(name_id)
                && let Some(class) = current.entity.get_as::<ClassEntity>()
            {
                let result = crate::compat::cpp_try!(self.class_members_inherited(
                    current,
                    class,
                    name,
                    filter,
                    !concrete_members,
                ));
                if result.binding.is_some() {
                    if let Some(d) = self.directives(current, limit) {
                        crate::compat::cpp_try!(self.nominate_directives(current, d, visit, limit));
                    }
                    return Ok(self.finish_unqualified(current, result));
                }
            }
            if let Some(d) = self.directives(current, limit) {
                has_pending = true;
                crate::compat::cpp_try!(self.nominate_directives(current, d, visit, limit));
            }
            if has_pending && current.kind == ScopeKind::Namespace {
                if let Some(top_key) = self.pending_.top_key() {
                    if top_key == Depth(current) {
                        let result = crate::compat::cpp_try!(self.merge_pending(
                            top_key,
                            None,
                            None,
                            (name_bit, name_id),
                            limit,
                            filter
                        ));
                        if result.binding.is_some() {
                            return Ok(self.finish_unqualified(current, result));
                        }
                    }
                } else {
                    has_pending = false;
                }
            }
            current_opt = current.parent.get();
        }
        Ok(LookupResult::default())
    }

    #[inline(always)]
    fn search_inline_set(
        &self,
        scope: &'g Scope,
        name_bit: u64,
        name_id: u32,
        limit: u32,
        visit: u32,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let mut result = LookupResult::default();
        self.frontier_.clear();
        crate::compat::cpp_try!(self.frontier_.push(scope));
        while let Some(current) = self.frontier_.pop() {
            if current.visit.get() == visit {
                continue;
            }
            current.visit.set(visit);
            let found = crate::compat::cpp_try!(
                self.own_declarations_with(current, name_bit, name_id, limit, filter)
            );
            if found.binding.is_some() {
                if result.binding.is_none() {
                    result = found;
                } else {
                    let mut merged = result;
                    crate::compat::cpp_try!(self.merge(&mut merged, &found));
                    result = merged;
                }
            }
            let entity = current.entity.get_as::<NamespaceEntity>().must();
            let mut member = entity.inline_members.get();
            while let Some(m) = member {
                crate::compat::cpp_try!(self.frontier_.push(m.scope.get().must()));
                member = m.next.get();
            }
        }
        Ok(result)
    }

    #[inline(never)]
    fn namespace_members(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        let visit = self.visit_.get().wrapping_add(1);
        self.visit_.set(visit);
        let name_bit = NameBit(name);
        let name_id = name.id();
        let limit = self.limit_.get();
        let mut result = LookupResult::default();
        crate::compat::cpp_try!(self.level_.assign(1, scope));
        while !self.level_.is_empty() && !result.found() {
            self.next_level_.clear();
            let level_len = self.level_.len();
            for j in 0..level_len {
                let nominated = self.level_.at(j);
                if nominated.visit.get() == visit {
                    continue;
                }
                let found = crate::compat::cpp_try!(
                    self.search_inline_set(nominated, name_bit, name_id, limit, visit, filter)
                );
                if found.found() {
                    if result.binding.is_none() {
                        result = found;
                    } else {
                        let mut merged = result;
                        crate::compat::cpp_try!(self.merge(&mut merged, &found));
                        result = merged;
                    }
                    continue;
                }
                crate::compat::cpp_try!(self.frontier_.push(nominated));
                let mut i = 0;
                while i < self.frontier_.len() {
                    let member = self.frontier_.at(i);
                    let mut directive = self.directives(member, limit);
                    while let Some(d) = directive {
                        let target = d.scope.get().must();
                        if target.visit.get() != visit {
                            crate::compat::cpp_try!(self.next_level_.push(target));
                        }
                        directive = d.next.get();
                    }
                    let entity = member.entity.get_as::<NamespaceEntity>().must();
                    let mut inline_member = entity.inline_members.get();
                    while let Some(im) = inline_member {
                        crate::compat::cpp_try!(self.frontier_.push(im.scope.get().must()));
                        inline_member = im.next.get();
                    }
                    i += 1;
                }
                self.frontier_.clear();
            }
            self.level_.swap_with(&self.next_level_);
        }
        Ok(result)
    }

    #[inline(never)]
    pub fn qualified(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        counter_increment!(self.lookups_);
        match scope.kind {
            ScopeKind::Class => {
                self.visit_.set(self.visit_.get().wrapping_add(1));
                self.class_members(scope, name, filter, false)
            }
            ScopeKind::Namespace => self.namespace_members(scope, name, filter),
            _ if scope.default_parameters() => {
                Ok(self.default_parameter_lookup(scope, name, filter))
            }
            _ => Ok(self.own_declarations_unlimited(scope, NameBit(name), name.id(), filter)),
        }
    }

    pub fn members(
        &self,
        scope: &'g Scope,
        name: &Identifier,
        filter: LookupFilter,
    ) -> Result<LookupResult<'g>, BadAlloc> {
        counter_increment!(self.lookups_);
        self.visit_.set(self.visit_.get().wrapping_add(1));
        self.class_members(scope, name, filter, true)
    }
}

#[inline(always)]
fn IsImportedFunction(scope: &Scope, binding: &Binding) -> bool {
    binding.introduced_by_using()
        && !ptr::eq(binding.entity.get().must().owner.ptr().cast_const(), scope)
}

impl<'g> TemplateOverloadKey<'g> {
    #[inline(always)]
    pub(super) fn new(
        scope: &'g Scope,
        name: &Identifier,
        r#type: *const Type,
        shape: *const Type,
    ) -> Self {
        Self {
            scope,
            name_id: name.id(),
            r#type,
            shape,
        }
    }

    #[inline(always)]
    pub(super) fn scope_name_id(&self) -> u64 {
        NameLookup::key_of_id(self.scope, self.name_id)
    }
}

impl FlatMapHash<ImportedFunctionKey> for ImportedFunctionHash {
    fn hash(&self, key: &ImportedFunctionKey) -> u64 {
        key.name ^ Mix64(key.entity.addr() as u64)
    }
}

impl<'g> FlatMapHash<TemplateOverloadKey<'g>> for TemplateOverloadHash {
    fn hash(&self, key: &TemplateOverloadKey<'g>) -> u64 {
        Mix64(
            key.scope_name_id()
                ^ Mix64(
                    (key.r#type.addr() as u64)
                        .wrapping_add(31u64.wrapping_mul(key.shape.addr() as u64)),
                ),
        )
    }
}

// The bit vector's length exception is unreachable here: ids and doubled hint
// lengths are bounded by u32-sized input on the pinned 64-bit host. Preserve
// bad_alloc without inventing a semantic/length diagnostic at lookup boundaries.
fn bit_allocation(error: StringError) -> BadAlloc {
    match error {
        StringError::Allocation(error) => error,
        StringError::Length(_) => unreachable!(),
    }
}

impl<'g> NameLookup<'g> {
    /// The root whose parameters a default-parameter scope shares, or the
    /// scope itself. Reads the index by the scope's address only.
    #[inline(never)]
    pub fn default_parameter_root(&self, scope: &'g Scope) -> &'g Scope {
        let index = self
            .default_parameter_root_index_
            .find(ptr::from_ref(scope).cast());
        if index != super::super::pointer_map_h::PointerMap::kMissing {
            self.default_parameter_roots_.at(index as usize).as_ref()
        } else {
            scope
        }
    }

    /// Arena-node twin of [`Self::default_parameter_root`], preserving
    /// `ArenaNode<'g, Scope>` without unsafe pointer recovery.
    pub fn default_parameter_root_node(&self, scope: ArenaNode<'g, Scope>) -> ArenaNode<'g, Scope> {
        let index = self
            .default_parameter_root_index_
            .find(scope.as_ptr().cast());
        if index != super::super::pointer_map_h::PointerMap::kMissing {
            self.default_parameter_roots_.at(index as usize)
        } else {
            scope
        }
    }

    pub fn index_default_parameters(
        &self,
        scope: ArenaNode<'g, Scope>,
        root: ArenaNode<'g, Scope>,
    ) -> Result<(), BadAlloc> {
        let mut index = self
            .default_parameter_root_index_
            .find(root.as_ptr().cast());
        if index == super::super::pointer_map_h::PointerMap::kMissing {
            index = self.default_parameter_roots_.len() as u32;
            crate::compat::cpp_try!(self.default_parameter_roots_.push(root));
        }
        crate::compat::cpp_try!(
            self.default_parameter_root_index_
                .set(scope.as_ptr().cast(), index)
        );
        if !ptr::eq(root.as_ref(), scope.as_ref()) {
            let mut binding = scope.get_same_link(|s| &s.bindings);
            while let Some(b) = binding {
                if b.as_ref().name.borrow().is_some() {
                    crate::compat::cpp_try!(self.declare(root.as_ref(), b));
                }
                binding = b.get_same_link(|x| &x.next);
            }
        }
        Ok(())
    }
}

type LookupCandidates<'g> = (
    Option<ArenaNode<'g, Binding>>,
    Option<ArenaNode<'g, FunctionList>>,
);
