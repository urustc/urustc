//! Translation of dev/src/sema/semantic_unit.h.
//! Graph owner parameterized by the monotonic arena lifetime `'g`. Arena records
//! and borrowed syntax/string identities retain source lifetimes. Fields are
//! physically reversed solely to give Rust the source's reverse declaration
//! destruction order.
#![forbid(unsafe_code)]
use super::analyzer_cpp::{ObjectAliasRows, WasmBindingRows};
use super::ast_types_h::{Initializer, ParameterClause};
use super::binding_records_h::Decomposition;
use super::coroutine_records_h::CoroutineFacts;
use super::declaration_records_h::RuntimeTypeEvaluation;
use super::entity_records_h::{ClassEntity, Entity, VariableEntity};
use super::expression_facts_h::DemandList;
use super::function_records_h::{ClosureFacts, FunctionEntity};
use super::lookup_h::NameLookup;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::Scope;
use super::semantic_types_h::Type;
use super::telemetry_h::{Counter, SmallCounter};
use super::type_table_h::TypeTable;
use crate::compat::arena_h::{ArenaNode, MonotonicArena};
use crate::compat::derived::GraphRef;
use crate::compat::reentrant::Slot;
use crate::compat::{BadAlloc, byte_string::BorrowedCStr};
use std::{
    cell::Cell,
    ffi::{c_char, c_void},
    ptr,
};

/// Transparent `Cell<Option<ArenaNode<'g, T>>>` slot providing both safe
/// monotonic-arena node/ref access and raw identity helpers for lowering.
#[repr(transparent)]
pub struct GraphNodeSlot<'g, T>(Cell<Option<ArenaNode<'g, T>>>);

impl<'g, T: 'g> GraphNodeSlot<'g, T> {
    #[inline(always)]
    pub const fn null() -> Self {
        Self(Cell::new(None))
    }

    #[inline(always)]
    pub fn node(&self) -> Option<ArenaNode<'g, T>> {
        self.0.get()
    }

    #[inline(always)]
    pub fn get(&self) -> Option<&'g T> {
        self.0.get().map(ArenaNode::as_ref)
    }

    #[inline(always)]
    pub fn handle(&self) -> Option<GraphRef<'g, T>> {
        self.0.get().map(ArenaNode::as_graph_ref)
    }

    #[inline(always)]
    pub fn ptr(&self) -> *mut T {
        self.0.get().map_or(ptr::null_mut(), ArenaNode::as_ptr)
    }

    #[inline(always)]
    pub fn is_null(&self) -> bool {
        self.0.get().is_none()
    }

    #[inline(always)]
    pub fn set(&self, target: Option<ArenaNode<'g, T>>) {
        self.0.set(target);
    }
}

/// The semantic graph of one translation unit, shared by the analyzer, the
/// lowering and the driver. `new_in` builds it over a monotonic arena branded
/// `'g`, and it drops before that arena storage is released. Every method takes
/// `&self`: the members that change after construction are `Cell`s (counters,
/// scalars, the global scope, the root demand list) and `reentrant::Slot`s
/// (the side tables and their indices), whose methods lend no reference into
/// them past a call; `types` is a `TypeTable<'g>` and `names` a
/// `NameLookup<'g>`, which change only through their own `Cell`s, `Slot`s and
/// slot storages; and `arena` is a copyable `MonotonicArena<'g>` handle that
/// borrows the enclosing `MonotonicArenaStorage`. So `&'g SemanticGraph<'g>`
/// may be shared directly by every holder of the graph with no `&mut` formed
/// after construction.
pub struct SemanticGraph<'g> {
    pub unnamed_member_definitions: Cell<bool>,
    pub local_classes: Slot<Vec<&'g ClassEntity>>,
    pub unnamed_local_ordinals: Slot<PointerMap>,
    pub local_discriminators: Slot<PointerMap>,
    pub inherited_root_list: Slot<Vec<&'g FunctionEntity>>,
    pub inherited_root_index: Slot<PointerMap>,
    pub throw_specification_list: Slot<Vec<ThrowSpecification<'g>>>,
    pub throw_specification_index: Slot<PointerMap>,
    pub abi_tag_list: Slot<Vec<AbiTags<'g>>>,
    pub abi_tag_index: Slot<PointerMap>,
    pub(super) wasm_bindings: WasmBindingRows<'g>,
    pub wasm_binding_index: Slot<PointerMap>,
    pub shutdown_functions: LifetimeFunctions<'g>,
    pub startup_functions: LifetimeFunctions<'g>,
    pub(super) object_aliases: ObjectAliasRows<'g>,
    pub object_alias_index: Slot<PointerMap>,
    pub symbol_attribute_list: Slot<Vec<SymbolAttributes<'g>>>,
    pub symbol_attribute_index: Slot<PointerMap>,
    pub decompositions: Slot<Vec<&'g Decomposition>>,
    pub decomposition_index: Slot<PointerMap>,
    pub asm_labels: Slot<Vec<BorrowedCStr<'g>>>,
    pub asm_label_index: Slot<PointerMap>,
    pub initializer_constructors: Slot<Vec<InitializerConstructor<'g>>>,
    pub initializer_constructor_heads: Slot<PointerMap>,
    pub c_parameter_scopes: Slot<Vec<ArenaNode<'g, Scope>>>,
    pub c_parameter_scope_index: Slot<PointerMap>,
    pub c_parameter_types: Slot<Vec<&'g [&'g Type]>>,
    pub c_parameter_index: Slot<PointerMap>,
    pub coroutines: Slot<Vec<ArenaNode<'g, CoroutineFacts>>>,
    pub coroutine_index: Slot<PointerMap>,
    pub closures: Slot<Vec<ArenaNode<'g, ClosureFacts>>>,
    pub closure_index: Slot<PointerMap>,
    pub nontrivial_destructors: Cell<u32>,
    pub base_steps: Cell<Counter>,
    pub substitution_failures: Cell<Counter>,
    pub partial_candidates: Cell<Counter>,
    pub value_substitutions: Cell<Counter>,
    pub instantiated_variables: Cell<Counter>,
    pub instantiated_arguments: Cell<Counter>,
    pub instantiated_functions: Cell<Counter>,
    pub instantiated_classes: Cell<Counter>,
    pub virtual_slots: Cell<Counter>,
    pub override_steps: Cell<Counter>,
    pub demands: Cell<Counter>,
    pub specializations: Cell<Counter>,
    pub candidates: Cell<Counter>,
    pub resolutions: Cell<Counter>,
    pub conversions: Cell<Counter>,
    pub expressions: Cell<Counter>,
    pub function_order_reuses: Cell<Counter>,
    pub function_order_builds: Cell<Counter>,
    pub constant_call_reuses: Cell<Counter>,
    pub constant_call_builds: Cell<Counter>,
    pub constant_steps: Cell<Counter>,
    pub constant_evaluations: Cell<Counter>,
    pub entities: Cell<SmallCounter>,
    pub bindings: Cell<u32>,
    pub scopes: Cell<u32>,
    pub local_types: Cell<u32>,
    pub scope_cleanup_functions: Slot<Vec<&'g FunctionEntity>>,
    pub scope_cleanup_indices: Slot<PointerMap>,
    pub runtime_bound_plans: Slot<Vec<&'g RuntimeTypeEvaluation>>,
    pub runtime_bound_sites: Slot<PointerMap>,
    pub may_alias_types: Slot<Vec<&'g Type>>,
    pub last_root_demand: GraphNodeSlot<'g, DemandList>,
    pub root_demands: GraphNodeSlot<'g, DemandList>,
    pub global: GraphNodeSlot<'g, Scope>,
    pub names: NameLookup<'g>,
    pub types: TypeTable<'g>,
    pub arena: MonotonicArena<'g>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializerConstructor<'g> {
    pub constructor: &'g FunctionEntity,
    pub next: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolAttributes<'g> {
    pub section: Option<BorrowedCStr<'g>>,
    pub weak: bool,
    pub used: bool,
    pub has_visibility: bool,
    pub visibility: super::ir_symbol_model_h::SymbolVisibility,
}

#[derive(Clone, Copy)]
pub(super) struct ObjectAliasRow<'g> {
    pub(super) entity: GraphRef<'g, Entity>,
    pub(super) target: BorrowedCStr<'g>,
    pub(super) location: u32,
}

/// A copied source alias row. The spelling remains thin until demanded.
pub(super) struct ObjectAliasView<'graph> {
    pub(super) entity: GraphRef<'graph, Entity>,
    pub(super) target: BorrowedCStr<'graph>,
    pub(super) location: u32,
}

#[derive(Clone, Copy)]
pub struct LifetimeFunction<'g> {
    pub function: &'g FunctionEntity,
    pub priority: u32,
}

pub struct LifetimeFunctions<'g> {
    pub entries: Slot<Vec<LifetimeFunction<'g>>>,
    pub index: Slot<PointerMap>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct WasmBindingRow<'g> {
    pub(super) module: Option<BorrowedCStr<'g>>,
    pub(super) import_name: Option<BorrowedCStr<'g>>,
    pub(super) export_name: Option<BorrowedCStr<'g>>,
}

/// Lazily demanded names tied to the graph that owns the spelling bytes.
#[derive(Default)]
pub struct WasmBindingView<'a> {
    pub module: Option<BorrowedCStr<'a>>,
    pub import_name: Option<BorrowedCStr<'a>>,
    pub export_name: Option<BorrowedCStr<'a>>,
}

pub(super) enum WasmBindingField {
    Module,
    Import,
    Export,
}

impl<'g> SemanticGraph<'g> {
    #[inline(always)]
    pub(super) fn alias_rows(&self) -> &ObjectAliasRows<'g> {
        &self.object_aliases
    }

    #[inline(always)]
    pub(super) fn wasm_rows(&self) -> &WasmBindingRows<'g> {
        &self.wasm_bindings
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbiTags<'g> {
    pub tags: &'g [BorrowedCStr<'g>],
}
const _: () = assert!(
    std::mem::size_of::<AbiTags<'_>>() == 2 * size_of::<usize>()
        && std::mem::align_of::<AbiTags<'_>>() == size_of::<usize>()
);

#[derive(Clone, Copy)]
pub struct ThrowSpecification<'g> {
    pub types: &'g [&'g Type],
}

impl<'g> SemanticGraph<'g> {
    #[inline(always)]
    pub fn set_global(&self, scope: ArenaNode<'g, Scope>) {
        self.global.set(Some(scope));
    }

    #[inline(always)]
    pub fn global_node(&self) -> Option<ArenaNode<'g, Scope>> {
        self.global.node()
    }

    #[inline(always)]
    pub fn global_ref(&self) -> Option<&'g Scope> {
        self.global.get()
    }

    #[inline(always)]
    pub fn global_ptr(&self) -> *mut Scope {
        self.global.ptr()
    }

    #[inline(always)]
    pub fn root_demands_node(&self) -> Option<ArenaNode<'g, DemandList>> {
        self.root_demands.node()
    }

    #[inline(always)]
    pub fn root_demands_ref(&self) -> Option<&'g DemandList> {
        self.root_demands.get()
    }

    #[inline(always)]
    pub fn root_demands_ptr(&self) -> *mut DemandList {
        self.root_demands.ptr()
    }

    #[inline(always)]
    pub fn append_root_demand(&self, demand: ArenaNode<'g, DemandList>) {
        if let Some(last) = self.last_root_demand.node() {
            last.set_same_link(|d| &d.next, Some(demand));
        } else {
            self.root_demands.set(Some(demand));
        }
        self.last_root_demand.set(Some(demand));
    }

    pub fn coroutine_node(
        &self,
        function: *const FunctionEntity,
    ) -> Option<ArenaNode<'g, CoroutineFacts>> {
        let index = self.coroutine_index.find(function.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.coroutines.at(index as usize))
        }
    }

    pub fn coroutine_ref(&self, function: *const FunctionEntity) -> Option<&'g CoroutineFacts> {
        self.coroutine_node(function).map(ArenaNode::as_ref)
    }

    pub fn coroutine(&self, function: *const FunctionEntity) -> *const CoroutineFacts {
        self.coroutine_node(function)
            .map_or(ptr::null(), |node| node.as_ptr().cast_const())
    }

    pub fn set_coroutine(
        &self,
        function: *const FunctionEntity,
        facts: ArenaNode<'g, CoroutineFacts>,
    ) -> Result<(), BadAlloc> {
        let index = self.coroutines.len() as u32;
        self.coroutine_index.set(function.cast(), index)?;
        self.coroutines.push(facts)
    }

    pub fn c_parameter_scope_node(
        &self,
        clause: *const ParameterClause,
    ) -> Option<ArenaNode<'g, Scope>> {
        let index = self.c_parameter_scope_index.find(clause.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.c_parameter_scopes.at(index as usize))
        }
    }

    pub fn c_parameter_scope(&self, clause: *const ParameterClause) -> *mut Scope {
        self.c_parameter_scope_node(clause)
            .map_or(ptr::null_mut(), ArenaNode::as_ptr)
    }

    pub fn set_c_parameter_scope(
        &self,
        clause: *const ParameterClause,
        scope: ArenaNode<'g, Scope>,
    ) -> Result<(), BadAlloc> {
        let index = self.c_parameter_scopes.len() as u32;
        self.c_parameter_scope_index.set(clause.cast(), index)?;
        self.c_parameter_scopes.push(scope)
    }

    pub fn runtime_bounds_ref(&self, site: *const c_void) -> Option<&'g RuntimeTypeEvaluation> {
        let index = self.runtime_bound_sites.find(site);
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.runtime_bound_plans.at(index as usize))
        }
    }

    pub fn runtime_bounds(&self, site: *const c_void) -> *const RuntimeTypeEvaluation {
        self.runtime_bounds_ref(site)
            .map_or(ptr::null(), ptr::from_ref)
    }

    pub fn set_runtime_bounds(
        &self,
        site: *const c_void,
        bounds: &'g RuntimeTypeEvaluation,
    ) -> Result<(), BadAlloc> {
        let index = self.runtime_bound_plans.len() as u32;
        self.runtime_bound_sites.set(site, index)?;
        self.runtime_bound_plans.push(bounds)
    }

    pub fn scope_cleanup_ref(&self, variable: *const VariableEntity) -> Option<&'g FunctionEntity> {
        let index = self.scope_cleanup_indices.find(variable.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.scope_cleanup_functions.at(index as usize))
        }
    }

    pub fn scope_cleanup(&self, variable: *const VariableEntity) -> *const FunctionEntity {
        self.scope_cleanup_ref(variable)
            .map_or(ptr::null(), ptr::from_ref)
    }

    pub fn set_scope_cleanup(
        &self,
        variable: *const VariableEntity,
        function: &'g FunctionEntity,
    ) -> Result<(), BadAlloc> {
        let index = self.scope_cleanup_functions.len() as u32;
        self.scope_cleanup_indices.set(variable.cast(), index)?;
        self.scope_cleanup_functions.push(function)
    }

    pub fn c_parameter_objects_slice(
        &self,
        clause: *const ParameterClause,
    ) -> Option<&'g [&'g Type]> {
        let index = self.c_parameter_index.find(clause.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.c_parameter_types.at(index as usize))
        }
    }

    pub fn set_c_parameter_objects(
        &self,
        clause: *const ParameterClause,
        types: &'g [&'g Type],
    ) -> Result<(), BadAlloc> {
        let index = self.c_parameter_types.len() as u32;
        self.c_parameter_index.set(clause.cast(), index)?;
        self.c_parameter_types.push(types)
    }

    pub fn closure_facts_node(
        &self,
        entity: *const ClassEntity,
    ) -> Option<ArenaNode<'g, ClosureFacts>> {
        if self.closures.is_empty() {
            return None;
        }
        let index = self.closure_index.find(entity.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.closures.at(index as usize))
        }
    }

    pub fn closure_facts_ref(&self, entity: *const ClassEntity) -> Option<&'g ClosureFacts> {
        self.closure_facts_node(entity).map(ArenaNode::as_ref)
    }

    pub fn closure_facts(&self, entity: *const ClassEntity) -> *const ClosureFacts {
        self.closure_facts_node(entity)
            .map_or(ptr::null(), |node| node.as_ptr().cast_const())
    }

    pub fn closure_call(&self, entity: *const ClassEntity) -> Option<&'g FunctionEntity> {
        self.closure_facts_ref(entity)?.call.get()
    }

    pub fn note_initializer_constructor(
        &self,
        initializer: *const Initializer,
        constructor: &'g FunctionEntity,
    ) -> Result<(), BadAlloc> {
        let head = self.initializer_constructor_heads.find(initializer.cast());
        if head != PointerMap::kMissing
            && ptr::eq(
                self.initializer_constructors.at(head as usize).constructor,
                constructor,
            )
        {
            return Ok(());
        }
        self.initializer_constructor_heads.set(
            initializer.cast(),
            self.initializer_constructors.len() as u32,
        )?;
        self.initializer_constructors.push(InitializerConstructor {
            constructor,
            next: head,
        })
    }

    pub fn asm_label_cstr(&self, entity: *const Entity) -> Option<BorrowedCStr<'g>> {
        if self.asm_labels.is_empty() {
            return None;
        }
        let index = self.asm_label_index.find(entity.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.asm_labels.at(index as usize))
        }
    }

    pub fn asm_label(&self, entity: *const Entity) -> *const c_char {
        self.asm_label_cstr(entity)
            .map_or(ptr::null(), BorrowedCStr::as_ptr)
    }

    pub fn set_asm_label(
        &self,
        entity: *const Entity,
        label: BorrowedCStr<'g>,
    ) -> Result<(), BadAlloc> {
        self.asm_label_index
            .set(entity.cast(), self.asm_labels.len() as u32)?;
        self.asm_labels.push(label)
    }

    pub fn decomposition_ref(&self, object: *const Entity) -> Option<&'g Decomposition> {
        if self.decompositions.is_empty() {
            return None;
        }
        let index = self.decomposition_index.find(object.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.decompositions.at(index as usize))
        }
    }

    pub fn decomposition(&self, object: *const Entity) -> *const Decomposition {
        self.decomposition_ref(object)
            .map_or(ptr::null(), ptr::from_ref)
    }

    pub fn set_decomposition(
        &self,
        object: *const Entity,
        record: &'g Decomposition,
    ) -> Result<(), BadAlloc> {
        self.decomposition_index
            .set(object.cast(), self.decompositions.len() as u32)?;
        self.decompositions.push(record)
    }

    pub fn symbol_attributes_copy(&self, entity: *const Entity) -> Option<SymbolAttributes<'g>> {
        if self.symbol_attribute_list.is_empty() {
            return None;
        }
        let index = self.symbol_attribute_index.find(entity.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.symbol_attribute_list.at(index as usize))
        }
    }

    pub fn symbol_attributes(&self, entity: *const Entity) -> *const SymbolAttributes<'g> {
        if self.symbol_attribute_list.is_empty() {
            return ptr::null();
        }
        let index = self.symbol_attribute_index.find(entity.cast());
        if index == PointerMap::kMissing {
            ptr::null()
        } else {
            self.symbol_attribute_list
                .as_ptr()
                .wrapping_add(index as usize)
        }
    }

    pub fn update_symbol_attributes<R>(
        &self,
        entity: *const Entity,
        f: impl FnOnce(&mut SymbolAttributes<'g>) -> R,
    ) -> Result<R, BadAlloc> {
        let index = self.symbol_attributes_index_for(entity)?;
        Ok(self.symbol_attribute_list.update_at(index, f))
    }

    #[inline(always)]
    fn symbol_attributes_index_for(&self, entity: *const Entity) -> Result<usize, BadAlloc> {
        let index = self.symbol_attribute_index.find(entity.cast());
        if index != PointerMap::kMissing {
            return Ok(index as usize);
        }
        let index = self.symbol_attribute_list.len();
        self.symbol_attribute_index
            .set(entity.cast(), index as u32)?;
        self.symbol_attribute_list.push(SymbolAttributes {
            section: None,
            weak: false,
            used: false,
            has_visibility: false,
            visibility: super::ir_symbol_model_h::SV_DEFAULT,
        })?;
        Ok(index)
    }

    pub fn default_symbol_visibility(
        &self,
        entity: *const Entity,
        visibility: super::ir_symbol_model_h::SymbolVisibility,
    ) -> Result<(), BadAlloc> {
        let index = self.symbol_attributes_index_for(entity)?;
        let mut own = self.symbol_attribute_list.at(index);
        if !own.has_visibility {
            own.has_visibility = true;
            own.visibility = visibility;
            self.symbol_attribute_list.set_at(index, own);
        }
        Ok(())
    }

    pub fn abi_tags_slice(&self, owner: *const c_void) -> Option<&'g [BorrowedCStr<'g>]> {
        if self.abi_tag_list.is_empty() {
            return None;
        }
        let index = self.abi_tag_index.find(owner.cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.abi_tag_list.at(index as usize).tags)
        }
    }

    pub fn abi_tags(&self, owner: *const c_void) -> *const AbiTags<'g> {
        if self.abi_tag_list.is_empty() {
            return ptr::null();
        }
        let index = self.abi_tag_index.find(owner.cast());
        if index == PointerMap::kMissing {
            ptr::null()
        } else {
            self.abi_tag_list.as_ptr().wrapping_add(index as usize)
        }
    }

    pub fn set_abi_tags(&self, owner: *const c_void, tags: AbiTags<'g>) -> Result<(), BadAlloc> {
        let index = self.abi_tag_index.find(owner);
        if index != PointerMap::kMissing {
            self.abi_tag_list.set_at(index as usize, tags);
            return Ok(());
        }
        self.abi_tag_index
            .set(owner, self.abi_tag_list.len() as u32)?;
        self.abi_tag_list.push(tags)
    }

    pub fn set_abi_tags_slice(
        &self,
        owner: *const c_void,
        tags: &'g [BorrowedCStr<'g>],
    ) -> Result<(), BadAlloc> {
        self.set_abi_tags(owner, AbiTags { tags })
    }

    pub fn has_abi_tags(&self) -> bool {
        !self.abi_tag_list.is_empty()
    }

    pub fn throw_specification(&self, function: *const Entity) -> *const ThrowSpecification<'g> {
        if self.throw_specification_list.is_empty() {
            return ptr::null();
        }
        let index = self.throw_specification_index.find(function.cast());
        if index == PointerMap::kMissing {
            ptr::null()
        } else {
            self.throw_specification_list
                .as_ptr()
                .wrapping_add(index as usize)
        }
    }

    pub fn throw_specification_types(&self, function: &Entity) -> Option<&'g [&'g Type]> {
        if self.throw_specification_list.is_empty() {
            return None;
        }
        let index = self
            .throw_specification_index
            .find(ptr::from_ref(function).cast());
        if index == PointerMap::kMissing {
            None
        } else {
            Some(self.throw_specification_list.at(index as usize).types)
        }
    }

    pub fn set_throw_specification(
        &self,
        function: *const Entity,
        specification: ThrowSpecification<'g>,
    ) -> Result<(), BadAlloc> {
        self.throw_specification_index
            .set(function.cast(), self.throw_specification_list.len() as u32)?;
        self.throw_specification_list.push(specification)
    }

    pub fn set_throw_specification_types(
        &self,
        function: &Entity,
        types: &'g [&'g Type],
    ) -> Result<(), BadAlloc> {
        self.set_throw_specification(ptr::from_ref(function), ThrowSpecification { types })
    }

    pub fn inherited_root(&self, function: &'g FunctionEntity) -> Option<&'g FunctionEntity> {
        if function.inherited.is_null() || self.inherited_root_list.is_empty() {
            return function.inherited.get();
        }
        let index = self
            .inherited_root_index
            .find(ptr::from_ref(function).cast());
        if index == PointerMap::kMissing {
            function.inherited.get()
        } else {
            Some(self.inherited_root_list.at(index as usize))
        }
    }

    pub fn set_inherited_root(
        &self,
        function: *const FunctionEntity,
        root: &'g FunctionEntity,
    ) -> Result<(), BadAlloc> {
        self.inherited_root_index
            .set(function.cast(), self.inherited_root_list.len() as u32)?;
        self.inherited_root_list.push(root)
    }

    pub fn local_discriminator(&self, entity: *const Entity) -> u32 {
        let found = self.local_discriminators.find(entity.cast());
        if found == PointerMap::kMissing {
            0
        } else {
            found
        }
    }

    pub fn unnamed_local_ordinal(&self, entity: *const Entity) -> u32 {
        self.unnamed_local_ordinals.find(entity.cast())
    }
}
