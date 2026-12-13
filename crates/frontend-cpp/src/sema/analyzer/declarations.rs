#![forbid(unsafe_code)]
//! Translation of dev/src/sema/analyzer.cpp.
use super::analyzer_h::{
    Analyzer, AnalyzerFailure, MemberTemplate, MemberTemplateHash, MemberTemplateKey,
    MemberTemplateSet, Message, SubstitutionFailure,
};
use super::entity_records_h::{Entity, EntityKind, EntityRecord};
use super::identifier_table_h::Identifier;
use super::lookup_h::NameLookup;
use super::pointer_map_h::PointerMap;
use super::semantic_graph_h::SemanticError;
use super::semantic_graph_h::{Binding, BindingKind, Scope, ScopeKind};
use super::semantic_types_h::Type;
use super::semantic_unit_h::{
    GraphNodeSlot, ObjectAliasRow, SemanticGraph, WasmBindingField, WasmBindingRow, WasmBindingView,
};
use super::stack_budget_h::stack_bytes_used;
use super::telemetry_h::{Counter, SmallCounter};
use super::type_table_h::TypeTable;
use crate::compat::arena_h::{ArenaNode, MonotonicArena, MonotonicArenaStorage};
use crate::compat::arena_link::Link;
use crate::compat::arena_slice::OptChildList;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::{DraftVal, Node, RefNode};
use crate::compat::{BadAlloc, byte_string::BorrowedCStr, reentrant::Slot};
use std::cell::Cell;
use std::ffi::CStr;
use std::ptr;

// Single static sentinel retaining a unique address for deferred reserved calls.
static kDeferredCallBytes: [u8; 38] = *b"a deferred call of a reserved builtin\0";
pub(super) const kDeferredCall: Message =
    Message::new(match CStr::from_bytes_with_nul(&kDeferredCallBytes) {
        Ok(text) => text,
        Err(_) => unreachable!(),
    });

impl<'a> Analyzer<'a> {
    pub fn set_source_language(&self, options: &super::preprocessor_h::PreprocessorOptions) {
        self.c_source_
            .set(options.language == super::source_language_h::SourceLanguage::C);
        self.c_before_c99_.set(
            self.c_source_.get() && options.c_edition < super::source_language_h::CEdition::C99,
        );
        self.c23_.set(
            self.c_source_.get() && options.c_edition >= super::source_language_h::CEdition::C23,
        );
        self.c_pedantic_.set(
            self.c_source_.get()
                && options.extension_warnings != super::preprocessor_h::ExtensionWarnings::Disabled,
        );
        self.c_ms_anonymous_structs_
            .set(self.c_source_.get() && options.ms_anonymous_structs);
        self.c_freestanding_.set(options.c_freestanding);
        self.short_wchar_.set(options.short_wchar);
        self.c_language_.set(self.c_source_.get());
        self.conversions().set_c_source(
            self.c_source_.get(),
            options.gnu_c(),
            self.c_before_c99_.get(),
            self.c23_.get(),
        );
        if self.c23_.get() {
            self.conversions().set_c23_tag_lookup(Some(self.names_));
        }
        self.names_.set_c_source(self.c_source_.get());
    }

    pub fn set_cxx_edition(&self, edition: u8, diagnose_extensions: bool) -> Result<(), BadAlloc> {
        self.cxx_edition_.set(edition);
        self.cxx14_.set(edition >= 14);
        self.cxx17_.set(edition >= 17);
        self.cxx20_.set(edition >= 20);
        self.strict_cxx11_.set(edition == 11 && diagnose_extensions);
        if self.cxx20_.get() {
            self.types_.enable_char8()?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(super) fn new_entity_node<T: EntityRecord>(
        &self,
        kind: EntityKind,
        name: Option<&'a Identifier>,
        owner: Option<ArenaNode<'a, Scope>>,
        r#type: Option<&'a Type>,
    ) -> Result<ArenaNode<'a, T>, BadAlloc> {
        self.new_entity::<T>(kind, name, owner, r#type)
    }

    #[inline(never)]
    fn new_entity<T: EntityRecord>(
        &self,
        kind: EntityKind,
        name: Option<&'a Identifier>,
        owner: Option<ArenaNode<'a, Scope>>,
        r#type: Option<&'a Type>,
    ) -> Result<ArenaNode<'a, T>, BadAlloc> {
        let node = crate::compat::cpp_try!(T::alloc_in(self.arena_, kind));
        node.set_identity_link(|record| &record.entity_base().name, name);
        node.set_same_link(|record| &record.entity_base().owner, owner);
        node.set_link_ref(|record| &record.entity_base().r#type, r#type);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.graph_
                .entities
                .set(self.graph_.entities.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.graph_
                .entities
                .update(|mut counter| *counter.pre_increment());
        }
        Ok(node)
    }

    pub(super) fn copy_label_bytes(&self, bytes: &[u8]) -> Result<BorrowedCStr<'a>, BadAlloc> {
        self.arena_.copy_cstr(bytes)
    }

    #[inline(always)]
    pub(super) fn special_key_ref(
        &self,
        spelling: &CStr,
    ) -> Result<&'a Identifier, AnalyzerFailure> {
        self.special_key(spelling)
    }

    #[inline(never)]
    fn special_key(&self, spelling: &CStr) -> Result<&'a Identifier, AnalyzerFailure> {
        Ok(crate::compat::cpp_try!(
            self.identifiers_.intern_bytes(spelling.to_bytes())
        ))
    }

    /// Safe arena-node form of `new_scope`: allocates and links a new `Scope`
    /// in `self.arena_` without raw pointer writes.
    #[inline(always)]
    pub(super) fn new_scope_node(
        &self,
        kind: ScopeKind,
        parent: Option<ArenaNode<'a, Scope>>,
        print_parent: Option<ArenaNode<'a, Scope>>,
        entity: Option<ArenaNode<'a, Entity>>,
        label: Option<BorrowedCStr<'a>>,
    ) -> Result<ArenaNode<'a, Scope>, BadAlloc> {
        self.new_scope(kind, parent, print_parent, entity, label)
    }

    #[inline(never)]
    fn new_scope(
        &self,
        kind: ScopeKind,
        parent: Option<ArenaNode<'a, Scope>>,
        print_parent: Option<ArenaNode<'a, Scope>>,
        entity: Option<ArenaNode<'a, Entity>>,
        label: Option<BorrowedCStr<'a>>,
    ) -> Result<ArenaNode<'a, Scope>, BadAlloc> {
        let id = self.graph_.scopes.get();
        let scope = crate::compat::cpp_try!(self.arena_.alloc_node(Scope::zeroed(kind, id)));
        let scope_ref = scope.as_ref();
        scope_ref.set_dumped(true);
        scope_ref
            .lists
            .set(u8::from(kind == ScopeKind::TemplateParameters));
        self.graph_.scopes.set(id.wrapping_add(1));
        scope.set_same_link(|s| &s.parent, parent);
        scope_ref.set_has_parameter_packs(
            parent.is_some_and(|parent| Scope::has_parameter_packs(parent.as_ref())),
        );
        scope.set_same_link(|s| &s.entity, entity);
        scope.set_cstr_link(|s| &s.label, label);
        if kind == ScopeKind::Block
            && let Some(parent) = parent
        {
            scope_ref.initialized_at_entry.set(parent.initialized.get());
        }
        if let Some(print_parent) = print_parent {
            Self::attach_scope_node(scope, print_parent);
        }
        Ok(scope)
    }

    /// Safe arena-node form of `attach_scope`: appends `scope` to
    /// `print_parent`'s child list.
    pub(super) fn attach_scope_node(
        scope: ArenaNode<'a, Scope>,
        print_parent: ArenaNode<'a, Scope>,
    ) {
        if let Some(last) = print_parent.get_same_link(|s| &s.last_child) {
            last.set_same_link(|s| &s.next_sibling, Some(scope));
        } else {
            print_parent.set_same_link(|s| &s.children, Some(scope));
        }
        print_parent.set_same_link(|s| &s.last_child, Some(scope));
    }

    /// Safe arena-node form of `new_binding`: allocates and initializes a new
    /// `Binding` in `self.arena_`.
    #[inline(always)]
    pub(super) fn new_binding_node(
        &self,
        kind: BindingKind,
        name: Option<&'a Identifier>,
        entity: Option<ArenaNode<'a, Entity>>,
        r#type: Option<&'a Type>,
    ) -> Result<ArenaNode<'a, Binding>, BadAlloc> {
        self.new_binding(kind, name, entity, r#type)
    }

    #[inline(never)]
    fn new_binding(
        &self,
        kind: BindingKind,
        name: Option<&'a Identifier>,
        entity: Option<ArenaNode<'a, Entity>>,
        r#type: Option<&'a Type>,
    ) -> Result<ArenaNode<'a, Binding>, BadAlloc> {
        let ordinal = self.graph_.bindings.get().wrapping_add(1);
        let binding =
            crate::compat::cpp_try!(self.arena_.alloc_node(Binding::zeroed(kind, ordinal)));
        binding.set_identity_link(|b| &b.name, name);
        binding.set_same_link(|b| &b.entity, entity);
        binding.set_link_ref(|b| &b.r#type, r#type);
        self.graph_.bindings.set(ordinal);
        Ok(binding)
    }

    /// The caller propagates the returned exception immediately, as a throw.
    #[cold]
    #[inline(never)]
    pub(super) fn error(&self, location: u32, message: Message) -> AnalyzerFailure {
        match SemanticError::new(
            if location != 0 {
                location
            } else {
                self.substitution_location_.get()
            },
            message.text(),
        ) {
            Ok(error) => AnalyzerFailure::Semantic(error),
            Err(error) => AnalyzerFailure::Allocation(error),
        }
    }

    pub(super) fn defer_reserved_call(&self, location: u32) {
        self.failure_.set(SubstitutionFailure {
            message: Some(kDeferredCall),
            location,
            transient: false,
        });
    }

    /// The message stays valid while the recorded failure is unconsumed
    /// (Message's invariant).
    pub(super) fn substitution_error(
        &self,
        location: u32,
        message: Message,
        transient: bool,
    ) -> Result<bool, AnalyzerFailure> {
        if self.soft_substitution_.get() == 0 {
            return Err(self.error(location, message));
        }
        let mut failure = self.failure_.get();
        if failure.message.is_none() {
            failure = SubstitutionFailure {
                message: Some(message),
                location,
                transient,
            };
        }
        failure.transient = failure.transient || transient;
        self.failure_.set(failure);
        Ok(false)
    }

    pub(super) fn stack_half_used(&self) -> bool {
        let marker = 0u8;
        stack_bytes_used(self.stack_base_.get(), ptr::addr_of!(marker).addr())
            > self.stack_budget_.get() / 2
    }
}
#[cfg(not(feature = "telemetry-off"))]
fn zero_counter() -> Counter {
    0
}
#[cfg(feature = "telemetry-off")]
fn zero_counter() -> Counter {
    Counter::from_value(0)
}
#[cfg(not(feature = "telemetry-off"))]
fn zero_small() -> SmallCounter {
    0
}
#[cfg(feature = "telemetry-off")]
fn zero_small() -> SmallCounter {
    SmallCounter::from_value(0)
}
// Only this graph owner may publish rows that retain its arena strings.
// The wrappers carry the exact old storage layout and destruction order.
#[repr(transparent)]
pub(super) struct ObjectAliasRows<'g>(Slot<Vec<ObjectAliasRow<'g>>>);

#[repr(transparent)]
pub(super) struct WasmBindingRows<'g>(Slot<Vec<WasmBindingRow<'g>>>);

impl crate::compat::reentrant::SharedOwnerTarget for SemanticGraph<'_> {}

impl SemanticGraph<'_> {
    /// Allocate a monotonic arena and `SemanticGraph<'g>` on the stack, invoke
    /// `body`, and destroy the graph before its arena on return or error.
    pub fn with_for_target<R, E: From<BadAlloc>>(
        plain_char_unsigned: bool,
        target: super::target_model_h::Target,
        body: impl for<'g> FnOnce(&'g SemanticGraph<'g>) -> Result<R, E>,
    ) -> Result<R, E> {
        let mut storage = MonotonicArenaStorage::new();
        let graph = SemanticGraph::new_in(storage.monotonic(), plain_char_unsigned, target)?;
        body(&graph)
    }
}

impl<'g> SemanticGraph<'g> {
    #[inline(never)]
    pub fn new_in(
        arena: MonotonicArena<'g>,
        plain_char_unsigned: bool,
        target: super::target_model_h::Target,
    ) -> Result<Self, BadAlloc> {
        // Construct in C++ member declaration order (`types`, then `names`) so
        // partial-construction failure destroys `types` before returning.
        let types = crate::compat::cpp_try!(TypeTable::new_for_target(
            arena,
            plain_char_unsigned,
            target,
        ));
        let names = crate::compat::cpp_try!(NameLookup::new(arena));
        Ok(Self {
            unnamed_member_definitions: std::cell::Cell::new(false),
            local_classes: Slot::new(Vec::new()),
            unnamed_local_ordinals: Slot::new(PointerMap::new()),
            local_discriminators: Slot::new(PointerMap::new()),
            inherited_root_list: Slot::new(Vec::new()),
            inherited_root_index: Slot::new(PointerMap::new()),
            throw_specification_list: Slot::new(Vec::new()),
            throw_specification_index: Slot::new(PointerMap::new()),
            abi_tag_list: Slot::new(Vec::new()),
            abi_tag_index: Slot::new(PointerMap::new()),
            wasm_bindings: WasmBindingRows(Slot::new(Vec::new())),
            wasm_binding_index: Slot::new(PointerMap::new()),
            shutdown_functions: super::semantic_unit_h::LifetimeFunctions {
                entries: Slot::new(Vec::new()),
                index: Slot::new(PointerMap::new()),
            },
            startup_functions: super::semantic_unit_h::LifetimeFunctions {
                entries: Slot::new(Vec::new()),
                index: Slot::new(PointerMap::new()),
            },
            object_aliases: ObjectAliasRows(Slot::new(Vec::new())),
            object_alias_index: Slot::new(PointerMap::new()),
            symbol_attribute_list: Slot::new(Vec::new()),
            symbol_attribute_index: Slot::new(PointerMap::new()),
            decompositions: Slot::new(Vec::new()),
            decomposition_index: Slot::new(PointerMap::new()),
            asm_labels: Slot::new(Vec::new()),
            asm_label_index: Slot::new(PointerMap::new()),
            initializer_constructors: Slot::new(Vec::new()),
            initializer_constructor_heads: Slot::new(PointerMap::new()),
            c_parameter_scopes: Slot::new(Vec::new()),
            c_parameter_scope_index: Slot::new(PointerMap::new()),
            c_parameter_types: Slot::new(Vec::new()),
            c_parameter_index: Slot::new(PointerMap::new()),
            coroutines: Slot::new(Vec::new()),
            coroutine_index: Slot::new(PointerMap::new()),
            closures: Slot::new(Vec::new()),
            closure_index: Slot::new(PointerMap::new()),
            nontrivial_destructors: std::cell::Cell::new(0),
            base_steps: std::cell::Cell::new(zero_counter()),
            substitution_failures: std::cell::Cell::new(zero_counter()),
            partial_candidates: std::cell::Cell::new(zero_counter()),
            value_substitutions: std::cell::Cell::new(zero_counter()),
            instantiated_variables: std::cell::Cell::new(zero_counter()),
            instantiated_arguments: std::cell::Cell::new(zero_counter()),
            instantiated_functions: std::cell::Cell::new(zero_counter()),
            instantiated_classes: std::cell::Cell::new(zero_counter()),
            virtual_slots: std::cell::Cell::new(zero_counter()),
            override_steps: std::cell::Cell::new(zero_counter()),
            demands: std::cell::Cell::new(zero_counter()),
            specializations: std::cell::Cell::new(zero_counter()),
            candidates: std::cell::Cell::new(zero_counter()),
            resolutions: std::cell::Cell::new(zero_counter()),
            conversions: std::cell::Cell::new(zero_counter()),
            expressions: std::cell::Cell::new(zero_counter()),
            function_order_reuses: std::cell::Cell::new(zero_counter()),
            function_order_builds: std::cell::Cell::new(zero_counter()),
            constant_call_reuses: std::cell::Cell::new(zero_counter()),
            constant_call_builds: std::cell::Cell::new(zero_counter()),
            constant_steps: std::cell::Cell::new(zero_counter()),
            constant_evaluations: std::cell::Cell::new(zero_counter()),
            entities: std::cell::Cell::new(zero_small()),
            bindings: std::cell::Cell::new(0),
            scopes: std::cell::Cell::new(0),
            local_types: std::cell::Cell::new(0),
            scope_cleanup_functions: Slot::new(Vec::new()),
            scope_cleanup_indices: Slot::new(PointerMap::new()),
            runtime_bound_plans: Slot::new(Vec::new()),
            runtime_bound_sites: Slot::new(PointerMap::new()),
            may_alias_types: Slot::new(Vec::new()),
            last_root_demand: GraphNodeSlot::null(),
            root_demands: GraphNodeSlot::null(),
            global: GraphNodeSlot::null(),
            names,
            types,
            arena,
        })
    }

    pub fn reserve_names(&self, bindings: u32) -> Result<(), BadAlloc> {
        self.names.reserve(bindings)
    }

    #[inline(always)]
    pub fn view(this: &Self) -> &Self {
        this
    }

    pub fn object_alias_count(&self) -> usize {
        self.alias_rows().0.len()
    }

    pub(super) fn object_alias(&self, index: usize) -> super::semantic_unit_h::ObjectAliasView<'g> {
        let row = self.alias_rows().0.at(index);
        super::semantic_unit_h::ObjectAliasView {
            entity: row.entity,
            target: row.target,
            location: row.location,
        }
    }

    /// A duplicate compares the existing spelling. A new record publishes
    /// its index, then allocates the spelling, then appends the row.
    pub(super) fn record_object_alias(
        &self,
        entity: GraphRef<'g, Entity>,
        target: &[u8],
        location: u32,
    ) -> Result<bool, BadAlloc> {
        let entity_ptr = entity.as_ptr();
        let previous = self.object_alias_index.find(entity_ptr.cast());
        if previous != PointerMap::kMissing {
            let record = self.object_alias(previous as usize);
            return Ok(target == record.target.as_c_str().to_bytes());
        }
        crate::compat::cpp_try!(
            self.object_alias_index
                .set(entity_ptr.cast(), self.alias_rows().0.len() as u32)
        );
        let target = crate::compat::cpp_try!(self.arena.copy_cstr(target));
        crate::compat::cpp_try!(self.alias_rows().0.push(ObjectAliasRow {
            entity,
            target,
            location,
        }));
        Ok(true)
    }

    pub(super) fn wasm_bindings_empty(&self) -> bool {
        self.wasm_rows().0.is_empty()
    }

    pub(super) fn wasm_binding_view(&self, index: usize) -> WasmBindingView<'g> {
        let row = self.wasm_rows().0.at(index);
        WasmBindingView {
            module: row.module,
            import_name: row.import_name,
            export_name: row.export_name,
        }
    }

    fn own_wasm_binding_index(&self, entity: *const Entity) -> Result<usize, BadAlloc> {
        let index = self.wasm_binding_index.find(entity.cast());
        if index != PointerMap::kMissing {
            return Ok(index as usize);
        }
        let index = self.wasm_rows().0.len();
        crate::compat::cpp_try!(self.wasm_binding_index.set(entity.cast(), index as u32));
        crate::compat::cpp_try!(self.wasm_rows().0.push(WasmBindingRow::default()));
        Ok(index)
    }

    /// An existing spelling is read before a possible allocation.
    pub(super) fn set_wasm_binding_name(
        &self,
        function: &FunctionEntity,
        selected: WasmBindingField,
        name: &[u8],
    ) -> Result<bool, BadAlloc> {
        let index =
            crate::compat::cpp_try!(self.own_wasm_binding_index(ptr::from_ref(function).cast()));
        let mut row = self.wasm_rows().0.at(index);
        let field = match selected {
            WasmBindingField::Module => &mut row.module,
            WasmBindingField::Import => &mut row.import_name,
            WasmBindingField::Export => &mut row.export_name,
        };
        if let Some(existing) = *field {
            return Ok(name == existing.as_c_str().to_bytes());
        }
        *field = Some(crate::compat::cpp_try!(self.arena.copy_cstr(name)));
        self.wasm_rows().0.set_at(index, row);
        Ok(true)
    }
}
impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn TemplateParameterPack(parameter: &super::ast_types_h::TemplateParameter) -> bool {
        parameter.is_pack()
    }
}
impl<'a> super::analyzer_h::Analyzer<'a> {
    pub(super) fn encloses(
        outer: Option<&super::semantic_graph_h::Scope>,
        mut inner: Option<&super::semantic_graph_h::Scope>,
    ) -> bool {
        let Some(outer) = outer else {
            return false;
        };
        while let Some(scope) = inner {
            if ptr::eq(scope, outer) {
                return true;
            }
            inner = scope.parent.get();
        }
        false
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn check_template_parameter_name(
        &self,
        scope: Option<&Scope>,
        name: Option<&Identifier>,
        location: u32,
    ) -> Result<(), AnalyzerFailure> {
        let Some(name) = name else {
            return Ok(());
        };
        if self.template_depth_.get() == 0 {
            return Ok(());
        }
        let mut current = scope;
        while let Some(cur) = current {
            if cur.kind == ScopeKind::Namespace {
                break;
            }
            if cur.kind != ScopeKind::TemplateParameters {
                current = cur.parent.get();
                continue;
            }
            if let Some(entry) = self.names_.find(cur, name)
                && let Some(ty) = entry.r#type
                && let Some(param) = ty
                    .entity
                    .get_as::<super::entity_records_h::TemplateParameterEntity>()
                && param.qualifier.is_null()
            {
                return Err(Self::error(
                    self,
                    location,
                    super::analyzer_h::Message::new(
                        c"a template parameter redeclared within its scope",
                    ),
                ));
            }
            if !cur.dumped() {
                return Ok(());
            }
            current = cur.parent.get();
        }
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn enclosing_namespace(mut scope: &Scope) -> &Scope {
        while scope.kind != ScopeKind::Namespace {
            let Some(parent) = scope.parent.get() else {
                break;
            };
            scope = parent;
        }
        scope
    }
}

// Most analyzer fields are reentrant slots. Expand each initializer in
// source order, independently of the reverse field order used for Drop.
macro_rules! analyzer_defaults {
    (slot $value:expr) => { crate::compat::reentrant::Slot::new($value) };
    (direct $value:expr) => { $value };
    ($graph:ident, $identifiers:ident, $mode:ident; $($field:ident: $kind:ident $value:expr,)*) => {
        fn initial_state(
            $graph: &'a SemanticGraph<'a>,
            $identifiers: &'a dyn super::identifier_table_h::IdentifierInterner,
            $mode: super::analyzer_h::AnalysisMode,
        ) -> Self {
            Self {
                $($field: analyzer_defaults!($kind $value),)*
            }
        }
    };
}
impl<'a> Analyzer<'a> {
    /// Initialize a stationary `Analyzer` on the stack borrowing `graph` and
    /// `identifiers`, invoke `body`, and destroy it in place on exit.
    pub fn with_init<R, E: From<AnalyzerFailure>>(
        graph: &'a SemanticGraph<'a>,
        identifiers: &'a dyn super::identifier_table_h::IdentifierInterner,
        mode: super::analyzer_h::AnalysisMode,
        body: impl for<'s> FnOnce(
            crate::compat::initialized_fields::Stationary<'s, Analyzer<'a>>,
        ) -> Result<R, E>,
    ) -> Result<R, E> {
        crate::compat::initialized_fields::with_stationary(
            |slot| Analyzer::init_slot(slot, graph, identifiers, mode).map_err(E::from),
            body,
        )
    }

    pub fn configure<R>(
        this: &crate::compat::initialized_fields::Stationary<'_, Self>,
        f: impl FnOnce(&Self) -> R,
    ) -> R {
        f(this.shared_ref())
    }

    analyzer_defaults! { graph, identifiers, mode;
        scratch_pool_: direct crate::compat::owned::MonotonicOwnedVec::new(),
        scratch_level_: slot 0,
        precise_dependence_: slot false,
        graph_: direct graph,
        mode_: slot mode,
        hosted_: slot false,
        host_objects_: slot false,
        atomics_enabled_: slot true,
        cxx_edition_: slot 11,
        constexpr_step_limit_: slot Self::default_constexpr_step_limit,
        number_dialect_: slot super::number_literal_h::NumberDialect::Gnu,
        cxx14_: slot false,
        cxx17_: slot false,
        cxx20_: slot false,
        strict_cxx11_: slot false,
        class_deduction_index_: slot PointerMap::new(),
        class_deduction_sets_: slot Vec::new(),
        deduction_default_context_: direct crate::compat::reentrant::ScopedCellSliceChain::new(),
        exceptions_: slot true,
        ignore_narrowing_: slot false,
        positions_: slot None,
        types_: direct &graph.types,
        names_: direct &graph.names,
        identifiers_: direct identifiers,
        arena_: direct graph.arena,

        deferred_: slot Vec::new(),
        deferred_constexpr_: slot PointerMap::new(),
        constexpr_members_: slot PointerMap::new(),
        constexpr_constructor_facts_: slot PointerMap::new(),
        constexpr_queries_: slot 0,
        class_depth_: slot 0,
        unnamed_class_depth_: slot 0,
        template_depth_: slot 0,
        template_list_: slot None,
        template_scope_: slot None,
        template_owner_: slot None,
        owner_specifiers_: slot false,
        placeholder_home_: slot None,
        namespace_friend_class_: slot None,
        access_point_: slot None,
        access_scope_: slot None,
        explicit_specialization_: slot false,
        lexical_limit_: slot false,
        specialization_levels_: slot 0,
        template_entities_: slot Vec::new(),
        fixed_template_values_: slot Vec::new(),
        instantiation_depth_: slot 0,
        positional_: slot Vec::new(),
        placeholders_: slot super::flat_map_h::FlatMap::new(),
        decltype_placeholders_: slot super::flat_map_h::FlatMap::new(),
        equivalence_keying_: slot false,
        constraint_keying_: slot false,
        keyed_callee_lookup_: slot false,
        keyed_callee_: slot false,
        decltype_equivalents_: slot super::flat_map_h::FlatMap::new(),
        member_template_type_hashes_: slot PointerMap::new(),
        member_templates_: slot super::flat_map_h::FlatMap::new(),
        outside_member_index_: slot PointerMap::new(),
        outside_members_: slot Vec::new(),
        outside_paired_classes_: slot PointerMap::new(),
        member_partial_definitions_: slot PointerMap::new(),
        member_partial_patterns_: slot Vec::new(),
        partial_deduced_index_: slot PointerMap::new(),
        partial_deduced_: slot Vec::new(),
        parameter_positions_: slot PointerMap::new(),
        default_argument_scope_index_: slot PointerMap::new(),
        default_argument_scopes_: slot Vec::new(),
        default_argument_demand_: direct crate::compat::reentrant::ScopedMutSlot::new(),
        default_argument_demand_index_: slot PointerMap::new(),
        default_argument_demands_: slot Vec::new(),
        default_argument_frames_: slot super::flat_map_h::FlatMap::new(),
        placeholder_representatives_: slot PointerMap::new(),
        representatives_: slot Vec::new(),
        decltype_words_: slot Vec::new(),
        qualified_names_: slot Vec::new(),
        named_parameters_: direct crate::compat::reentrant::ScopedMutSlot::new(),
        keyed_dependent_: slot false,
        keyed_sizeof_pack_: slot false,
        ordering_argument_memo_: slot PointerMap::new(),
        decltype_substitutions_: slot super::flat_map_h::FlatMap::new(),
        pending_whole_arguments_: slot Vec::new(),
        pack_expansion_memo_: slot PointerMap::new(),
        alias_pack_parameters_: slot PointerMap::new(),
        captured_pack_bindings_: slot PointerMap::new(),
        anonymous_enums_: slot 0,
        suppress_implicit_: slot false,
        current_access_: slot super::token_kind_h::TokenKind::KW_PUBLIC,
        member_scope_: slot None,
        expression_scope_: slot None,
        naming_class_: slot None,
        last_functions_: slot None,

        last_callee_function_: direct std::cell::Cell::new(None),
        declarator_flags_: direct std::cell::Cell::new(0),
        last_prefix_: slot super::declaration_records_h::NamePrefix::empty(),
        declaration_class_: slot None,
        redeclared_: slot false,
        lone_class_attributes_: slot None,
        access_deferral_: slot None,
        fixed_access_probe_: slot None,
        fixed_access_depth_: slot 0,
        pending_access_: slot Vec::new(),
        friendships_: slot super::flat_map_h::FlatMap::new(),
        captured_: slot super::flat_map_h::FlatMap::new(),
        lambda_bodies_: slot 0,
        base_object_: slot None,
        c_source_: slot false,
        c_before_c99_: slot false,
        c23_: slot false,
        c_pedantic_: slot false,
        c_ms_anonymous_structs_: slot false,
        c_explicit_extension_: slot false,
        c_freestanding_: slot false,
        short_wchar_: slot false,
        c_language_: slot false,
        linkage_extern_: slot false,
        linkage_specified_: slot false,
        c_for_initializer_: slot super::analyzer_h::CForInitializer { scope: None, location: 0, },
        block_linkages_: slot Vec::new(),
        block_linkage_index_: slot PointerMap::new(),
        c_function_index_: slot PointerMap::new(),
        c_functions_: slot Vec::new(),
        c_function_linkage_index_: slot PointerMap::new(),
        c_function_linkages_: slot Vec::new(),
        c_variable_linkage_index_: slot PointerMap::new(),
        c_variable_linkages_: slot Vec::new(),
        c_alignment_index_: slot PointerMap::new(),
        c_alignment_declarations_: slot Vec::new(),
        c_tentative_definitions_: slot Vec::new(),
        c_inline_constraint_: direct crate::compat::reentrant::ScopedMutSlot::new(),
        c_function_constraints_: slot Vec::new(),
        stack_base_: slot 0,
        stack_budget_: slot super::stack_budget_h::stack_budget_bytes(),

        constructor_key_: slot None,
        destructor_key_: slot None,
        conversion_key_: slot None,
        nullptr_t_: slot None,
        func_: slot None,
        function_name_: slot None,
        pretty_function_: slot None,
        complex_keys_: slot [None; 3],
        int128_key_: slot None,
        builtin_names_: slot Vec::new(),
        assign_key_: slot None,
        new_array_key_: slot None,
        delete_array_key_: slot None,
        auto_placeholder_: slot None,
        decltype_auto_placeholder_: slot None,
        pending_prototype_: slot super::declaration_records_h::PendingPrototype::empty(),
        parameter_scratch_: slot Vec::new(),
        enumerator_scratch_: slot Vec::new(),
        expression_work_: slot Vec::new(),
        empty_subobjects_: slot Vec::new(),
        empty_work_: slot Vec::new(),
        layout_frames_: slot Vec::new(),
        bit_runs_: slot Vec::new(),
        bit_run_fields_: slot Vec::new(),
        empty_count_: slot 0,
        max_empty_offset_: slot 0,
        empty_record_limit_: slot 0,
        empty_record_tail_: slot 0,
        layout_budget_: slot 0,
        conflict_root_: slot None,
        conflict_hint_: slot super::declaration_records_h::EmptySubobject::empty(),

        conversions_: direct super::conversions_h::ConversionRules::new(&graph.types),
        body_: direct crate::compat::reentrant::ScopedMutChain::new(),
        switch_statement_: direct crate::compat::reentrant::ScopedStackSlot::new(),
        demanding_: slot None,
        demand_epoch_: slot 0,
        root_epoch_: slot 0,
        current_epoch_: slot 0,
        initializing_: slot None,
        flexible_list_: slot None,
        flexible_class_: slot None,
        flexible_given_: slot false,
        c_static_initializer_: slot false,
        c_constexpr_initializer_: slot false,
        c_legacy_initializer_: slot super::analyzer_h::CLegacyInitializer::None,
        unevaluated_: slot 0,
        immediate_name_index_: slot PointerMap::new(),
        immediate_names_: slot Vec::new(),
        outstanding_immediate_names_: slot 0,
        immediate_conversion_index_: slot PointerMap::new(),
        immediate_conversions_: slot Vec::new(),
        deferring_reserved_: slot 0,
        deferred_uses_: slot Vec::new(),
        deferring_: slot 0,
        type_info_: slot None,
        std_key_: slot None,
        initializer_list_key_: slot None,
        bad_alloc_key_: slot None,
        type_pack_element_key_: slot None,
        type_pack_element_: slot None,
        builtin_list_keys_: slot [None; 2],
        catch_parameters_: slot PointerMap::new(),
        trait_literal_classes_: slot PointerMap::new(),
        trivial_shape_classes_: slot PointerMap::new(),
        trivial_default_classes_: slot PointerMap::new(),
        copy_subobject_answers_: slot PointerMap::new(),
        template_arguments_: slot 0,
        callee_name_: slot false,
        member_callee_: slot None,
        soft_substitution_: slot 0,
        placeholders_made_: slot 0,
        ordering_template_defaults_: direct crate::compat::reentrant::ScopedStackSlot::new(),
        deduced_element_: slot -1,
        substitution_context_: slot None,
        deducing_call_: slot None,
        pending_lambda_: slot None,
        capture_scan_: slot None,

        lambda_frames_: direct crate::compat::reentrant::ScopedStackChain::new(),
        default_argument_scope_: slot None,
        decltype_call_: slot None,
        failure_: slot SubstitutionFailure::empty(),
        substitution_location_: slot 0,
        incomplete_classes_seen_: slot 0,
        potentially_throwing_: slot 0,
        plan_deleted_: slot false,
        auto_declarator_: slot false,
        placeholder_suffix_: slot None,
        c_definition_suffix_: slot None,
        repeated_type_bounds_: direct crate::compat::reentrant::ScopedStackSlot::new(),
        auto_deduced_: slot None,
        pretyped_: slot [None; 2],
        this_key_: slot None,
        range_for_identifiers_: slot [None; 10],
        invoker_key_: slot None,
        decltype_key_: slot None,
        value_key_: slot None,
        final_key_: slot None,
        override_key_: slot None,
        override_stack_: slot Vec::new(),
        pending_overrides_: slot Vec::new(),
        pending_throws_: slot Vec::new(),
        exception_overrides_: slot Vec::new(),
        nothrow_targets_: slot PointerMap::new(),
        base_path_memo_: slot PointerMap::new(),
        simple_hierarchies_: slot PointerMap::new(),
        base_table_: slot super::flat_map_h::FlatMap::new(),
        base_tables_: slot PointerMap::new(),
        chain_bottoms_: slot PointerMap::new(),
        chain_bottom_list_: slot Vec::new(),
        table_order_: slot Vec::new(),
        table_stack_: slot Vec::new(),
        table_facts_: slot Vec::new(),
        direct_bases_: slot super::flat_map_h::FlatMap::new(),
        direct_base_classes_: slot PointerMap::new(),
        access_paths_: slot PointerMap::new(),
        member_paths_: slot PointerMap::new(),
        access_unreached_: slot PointerMap::new(),
        access_location_: slot 0,
        using_names_: slot crate::compat::bit_vector::BitVector::new(),
        access_frontier_: slot PointerMap::new(),

        access_declarations_: slot Vec::new(),
        access_classes_: slot Vec::new(),
        access_target_: slot None,
        base_frames_: slot Vec::new(),
        base_leads_: slot PointerMap::new(),
        base_leads_target_: slot None,
        argument_demands_: slot Vec::new(),
        argument_demand_heads_: slot PointerMap::new(),
        top_argument_demand_head_: slot 0,
        argument_demanded_: slot super::flat_map_h::FlatMap::new(),
        member_address_index_: slot PointerMap::new(),
        member_addresses_: slot Vec::new(),
        override_visits_: slot PointerMap::new(),
        virtual_names_: slot PointerMap::new(),
        virtual_signatures_: slot PointerMap::new(),
        slot_chain_: slot Vec::new(),
        slot_work_: slot Vec::new(),
        itanium_primary_index_: slot PointerMap::new(),
        itanium_primaries_: slot Vec::new(),
        itanium_nearly_empty_: slot PointerMap::new(),
        itanium_seen_: slot PointerMap::new(),
        itanium_expanded_: slot PointerMap::new(),
        itanium_stack_: slot Vec::new(),
        itanium_walk_: slot Vec::new(),
        indirect_primary_set_: slot PointerMap::new(),
        has_indirect_: slot PointerMap::new(),
        has_indirect_stack_: slot Vec::new(),
        layout_claims_: slot false,
        claim_vbases_: slot PointerMap::new(),
        claim_heads_: slot PointerMap::new(),
        claim_entries_: slot Vec::new(),
        claim_nodes_: slot Vec::new(),
        claim_frames_: slot Vec::new(),
        claim_virtual_nodes_: slot PointerMap::new(),
        claimants_: slot PointerMap::new(),
        share_offsets_: slot Vec::new(),
        share_levels_: slot PointerMap::new(),
        share_heads_: slot PointerMap::new(),
        share_next_: slot Vec::new(),
        share_chain_: slot PointerMap::new(),
        chain_overriders_: slot super::flat_map_h::FlatMap::new(),
        chain_walk_: slot Vec::new(),
        virtual_base_index_: slot super::flat_map_h::FlatMap::new(),
        virtual_base_indexed_: slot PointerMap::new(),
        slot_level_index_: slot PointerMap::new(),
        slot_level_store_: slot Vec::new(),
        slot_level_chain_: slot Vec::new(),
        grouped_classes_: slot Vec::new(),
        virtual_base_scratch_: slot Vec::new(),
        virtual_base_marks_: slot PointerMap::new(),
        group_segments_: slot Vec::new(),
        group_entries_: slot Vec::new(),
        group_chain_: slot PointerMap::new(),
        group_shared_: slot PointerMap::new(),
        group_depths_: slot PointerMap::new(),
        group_subobjects_: slot Vec::new(),
        group_starts_: slot Vec::new(),
        group_members_: slot Vec::new(),
        group_candidates_: slot Vec::new(),
        binary_spine_: slot Vec::new(),

        labels_: slot Vec::new(),
        gotos_: slot Vec::new(),
        local_numbers_: slot super::flat_map_h::FlatMap::new(),
        closure_context_numbers_: slot super::flat_map_h::FlatMap::new(),
        goto_chain_: slot Vec::new(),
        label_chain_: slot Vec::new(),
        case_values_: slot Vec::new(),
        sequences_: slot Vec::new(),
        argument_scratch_: slot Vec::new(),
        direct_class_: slot None,
        eliding_direct_: slot false,
        alignment_type_: slot None,
        standard_only_: slot false,
        explicit_arguments_: direct crate::compat::reentrant::ScopedStackSlot::new(),
        converting_only_: slot false,
        demanded_variables_: slot Vec::new(),
        parameter_object_index_: slot PointerMap::new(),
        parameter_objects_: slot Vec::new(),
        explicit_instantiations_: slot Vec::new(),
        explicit_class_instantiations_: slot Vec::new(),
        named_instantiations_: slot Vec::new(),
        demanded_definitions_: slot Vec::new(),
        selected_specializations_: slot Vec::new(),
        inherited_specializations_: slot Vec::new(),
        inherited_heads_: slot super::flat_map_h::FlatMap::new(),
        pending_member_enums_: slot Vec::new(),
        evaluated_index_: slot PointerMap::new(),
        evaluated_: slot Vec::new(),
        scalar_initializer_index_: slot PointerMap::new(),
        c_static_value_index_: slot PointerMap::new(),
        c_static_values_: slot Vec::new(),
        scalar_initializers_: slot Vec::new(),
        stored_references_: slot PointerMap::new(),
        literal_index_: slot PointerMap::new(),
        literal_values_: slot Vec::new(),
        library_nans_: slot [None; 3],
        source_location_type_: slot None,
        source_location_fields_: slot [None; 4],
        source_immediate_index_: slot PointerMap::new(),
        source_immediates_: slot Vec::new(),
        text_literal_index_: slot PointerMap::new(),
        text_literals_: slot Vec::new(),
        constant_scratch_: slot crate::compat::rewind_pool::RewindPool::new(crate::compat::rewind_pool::PoolKind::Scratch),

        constant_stacks_: direct super::constant_frames_h::ConstantStacks::new(),
        noexcept_index_: slot PointerMap::new(),
        pending_member_initializers_: slot PointerMap::new(),
        pending_member_scopes_: slot Vec::new(),
        noexcepts_: slot Vec::new(),
        exception_comparisons_: slot Vec::new(),
        contextual_exception_index_: slot PointerMap::new(),
        contextual_exception_comparisons_: slot Vec::new(),
        checked_contextual_exceptions_: slot PointerMap::new(),
        defaulted_constexprs_: slot Vec::new(),
        class_instantiations_: slot Vec::new(),
        synthesized_: slot Vec::new(),
        candidates_: slot Vec::new(),
        overload_set_: slot Vec::new(),
        copy_frames_: slot Vec::new(),
        conversion_scratch_: slot Vec::new(),
        conversion_sets_: slot PointerMap::new(),
        conversion_set_list_: slot Vec::new(),
        conversion_set_scratch_: slot Vec::new(),
        conversion_path_: slot Vec::new(),
        conversion_hiding_: direct [
            crate::compat::reentrant::Slot::new(PointerMap::new()),
            crate::compat::reentrant::Slot::new(PointerMap::new()),
        ],
        conversion_seen_: slot PointerMap::new(),
        user_candidates_: slot Vec::new(),
        operand_options_: slot Vec::new(),
        ref_qualified_members_: slot 0,
        operator_keys_: slot Vec::new(),
        operator_set_: slot Vec::new(),
        converter_scratch_: slot Vec::new(),
        candidate_epoch_: slot 0,

        adl_functions_: slot Vec::new(),
        adl_namespaces_: slot Vec::new(),
        adl_enclosing_: slot Vec::new(),
        adl_pending_: slot Vec::new(),
        adl_classes_: slot Vec::new(),
        association_epoch_: slot 0,
        added_defaults_: slot PointerMap::new(),
        added_default_ordinals_: slot Vec::new(),
        default_ordinal_index_: slot PointerMap::new(),
        default_ordinals_: slot Vec::new(),
        empty_list_epoch_: slot 0,
        aggregate_arguments_: slot None,
        conversion_slots_: slot Vec::new(),
        conversion_count_: slot 0,
        specializations_: slot super::flat_map_h::FlatMap::new(),
        concept_evaluations_: slot super::flat_map_h::FlatMap::new(),
        template_constraint_index_: slot PointerMap::new(),
        function_constraint_index_: slot PointerMap::new(),
        placeholder_constraint_index_: slot PointerMap::new(),
        placeholder_constraints_: slot Vec::new(),
        template_constraints_: slot Vec::new(),
        constraint_atoms_: slot super::flat_map_h::FlatMap::new(),
        constraint_normalizations_: slot super::flat_map_h::FlatMap::new(),
        constraint_overload_groups_: slot PointerMap::new(),
        indexed_constraint_overloads_: slot Vec::new(),
        constraint_overloads_: slot super::flat_map_h::FlatMap::new(),
        constraint_subsumptions_: slot super::flat_map_h::FlatMap::new(),
        template_clause_index_: slot PointerMap::new(),
        template_clauses_: slot Vec::new(),

        specializing_: direct crate::compat::reentrant::ScopedCellSliceChain::new(),
        deduced_defaults_: slot super::flat_map_h::FlatMap::new(),
        partial_index_: slot super::flat_map_h::FlatMap::new(),
        partial_arguments_: slot super::flat_map_h::FlatMap::new(),
        partial_argument_predecessor_index_: slot PointerMap::new(),
        partial_argument_predecessors_: slot Vec::new(),
        partial_orderings_: slot super::flat_map_h::FlatMap::new(),
        function_orderings_: slot super::flat_map_h::FlatMap::new(),
        template_template_parameters_: slot super::flat_map_h::FlatMap::new(),
        template_name_placeholders_: slot super::flat_map_h::FlatMap::new(),
        alias_specializations_: slot super::flat_map_h::FlatMap::new(),
        synthesized_templates_: slot Vec::new(),
        synthesized_values_: slot Vec::new(),
        explicit_index_: slot PointerMap::new(),
        alias_alignments_: slot PointerMap::new(),
        aligned_variables_: slot PointerMap::new(),
        representation_index_: slot PointerMap::new(),
        representation_bits_: slot Vec::new(),
        unbound_defaults_: slot super::flat_map_h::FlatMap::new(),
        fact_free_defaults_: slot PointerMap::new(),
        named_binding_: slot None,
        type_id_alignment_: slot 0,
        alias_index_: slot PointerMap::new(),
        alias_facts_: slot Vec::new(),
        explicits_: slot Vec::new(),
        naming_index_: slot PointerMap::new(),
        namings_: slot Vec::new(),
    }

    #[inline(never)]
    fn init_slot<'s>(
        slot: crate::compat::initialized_fields::StationarySlot<'s, Self>,
        graph: &'a SemanticGraph<'a>,
        identifiers: &'a dyn super::identifier_table_h::IdentifierInterner,
        mode: super::analyzer_h::AnalysisMode,
    ) -> Result<crate::compat::initialized_fields::Initialized<'s, Self>, AnalyzerFailure> {
        let value = Self::initial_state(graph, identifiers, mode);
        slot.init_shared(value, |analyzer| {
            analyzer.constructor_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"<constructor>")
            )));
            analyzer.destructor_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"~")
            )));
            analyzer.conversion_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"operator <conversion>")
            )));
            analyzer.nullptr_t_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"nullptr_t")
            )));
            analyzer.func_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"__func__")
            )));
            analyzer.function_name_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"__FUNCTION__")
            )));
            analyzer.pretty_function_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"__PRETTY_FUNCTION__")
            )));
            analyzer.complex_keys_.set_at(
                0,
                Some(crate::compat::cpp_try!(
                    analyzer.special_key_ref(c"_Complex")
                )),
            );
            analyzer.complex_keys_.set_at(
                1,
                Some(crate::compat::cpp_try!(
                    analyzer.special_key_ref(c"__complex__")
                )),
            );
            analyzer.complex_keys_.set_at(
                2,
                Some(crate::compat::cpp_try!(
                    analyzer.special_key_ref(c"__complex")
                )),
            );
            analyzer.int128_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"__int128")
            )));
            analyzer.assign_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"operator=")
            )));
            analyzer.new_array_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"operatornew[]")
            )));
            analyzer.delete_array_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"operatordelete[]")
            )));
            analyzer.this_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"this")
            )));
            analyzer.decltype_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"decltype(...)")
            )));
            analyzer.value_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"value(...)")
            )));
            analyzer.final_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"final")
            )));
            analyzer.override_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"override")
            )));
            analyzer.std_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"std")
            )));
            analyzer
                .initializer_list_key_
                .set(Some(crate::compat::cpp_try!(
                    analyzer.special_key_ref(c"initializer_list")
                )));
            analyzer.bad_alloc_key_.set(Some(crate::compat::cpp_try!(
                analyzer.special_key_ref(c"bad_alloc")
            )));
            analyzer
                .type_pack_element_key_
                .set(Some(crate::compat::cpp_try!(
                    analyzer.special_key_ref(c"__type_pack_element")
                )));
            let auto_name = crate::compat::cpp_try!(analyzer.identifiers_.intern_bytes(b"auto"));
            let auto_placeholder = crate::compat::cpp_try!(
                analyzer.new_entity_node::<super::entity_records_h::TemplateParameterEntity>(
                    EntityKind::TemplateParameter,
                    Some(auto_name),
                    None,
                    None,
                )
            );
            let auto_ty = crate::compat::cpp_try!(analyzer.types_.named(
                super::semantic_types_h::TypeKind::TemplateParameter,
                auto_placeholder.upcast(),
            ));
            analyzer.auto_placeholder_.set(Some(auto_ty));
            auto_placeholder.set_link_ref(|p| &p.base.r#type, Some(auto_ty));
            let decltype_auto_name =
                crate::compat::cpp_try!(analyzer.identifiers_.intern_bytes(b"decltype(auto)"));
            let decltype_auto_placeholder = crate::compat::cpp_try!(
                analyzer.new_entity_node::<super::entity_records_h::TemplateParameterEntity>(
                    EntityKind::TemplateParameter,
                    Some(decltype_auto_name),
                    None,
                    None,
                )
            );
            let decltype_auto_ty = crate::compat::cpp_try!(analyzer.types_.named(
                TypeKind::TemplateParameter,
                decltype_auto_placeholder.upcast(),
            ));
            analyzer
                .decltype_auto_placeholder_
                .set(Some(decltype_auto_ty));
            decltype_auto_placeholder.set_link_ref(|p| &p.base.r#type, Some(decltype_auto_ty));
            analyzer
                .pending_prototype_
                .set(super::declaration_records_h::PendingPrototype::empty());
            Ok(())
        })
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn declarations(
        &self,
        list: &'a OptChildList<Decl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        for decl in list.iter() {
            crate::compat::cpp_try!(self.declaration(decl.get().must(), scope));
        }
        Ok(())
    }

    pub(super) fn class_node(&self, cls: &'a ClassEntity) -> ArenaNode<'a, ClassEntity> {
        let handle = cls
            .scope
            .get()
            .and_then(|s| s.entity.handle())
            .or_else(|| cls.base.r#type.get().and_then(|t| t.entity.handle()))
            .and_then(|e| e.downcast::<ClassEntity>())
            .must();
        self.arena_.own_graph(handle)
    }
}

use super::analysis_records_h::BodyContext;
use super::analyzer_h::DeclaratorUse;
use super::ast_declarations_h::*;
use super::ast_names_h::{Name, NameComponentKind, TemplateArgument};
use super::ast_types_h::{
    DeclSpecKind, TemplateParameter, TemplateParameterKind, TemplateParameterList,
};
use super::declaration_records_h::{DeclaredName, Specifiers};
use super::entity_records_h::{
    ClassEntity, EnumEntity, InheritedConstructorBase, NamespaceAliasEntity, NamespaceEntity,
    NamespaceList, TemplateParameterEntity,
};
use super::function_records_h::{AllocationRole, FunctionEntity, head_ref, pattern_ref};
use super::fundamental_type_h::FundamentalType;
use super::lookup_h::{LookupFilter, LookupResult};
use super::semantic_types_h::{RefQualifier, TypeKind};
use super::small_list_h::SmallList;
use super::template_records_h::IsClassTemplate;
use super::token_kind_h::TokenKind;
use crate::compat::{byte_string::ByteString, vector};

impl super::flat_map_h::FlatMapHash<MemberTemplateKey> for MemberTemplateHash {
    fn hash(&self, key: &MemberTemplateKey) -> u64 {
        ((key.scope.addr() as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ key.name.addr() as u64)
            .wrapping_mul(0x100000001b3)
            ^ key.head.addr() as u64
            ^ u64::from(key.signature)
    }
}
fn IsNamespaceBinding(binding: Option<&Binding>) -> bool {
    binding.is_some_and(|binding| {
        binding.kind == BindingKind::Namespace || binding.kind == BindingKind::NamespaceAlias
    })
}
fn TemplateParameterName(parameter: &TemplateParameter) -> Option<&Identifier> {
    let mut declarator = parameter.declarator.get();
    while let Some(d) = declarator {
        if let Some(n) = d.get().name.get()
            && !n.qualified()
            && n.get().last_component().kind == NameComponentKind::Identifier
        {
            return n.get().last_component().identifier();
        }
        declarator = d.get().nested.get();
    }
    None
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn declaration(
        &self,
        decl: Node<'a, Decl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        crate::compat::cpp_try!(Self::check_stack(self, decl.location));
        match decl.kind {
            DeclKind::Empty => Ok(()),
            DeclKind::Asm => {
                let home = self.declaration_scope(scope.as_ref()).kind;
                let asm = decl.cast::<AsmDecl>();
                self.asm_declaration(asm, home, |text| {
                    // The stationary graph owns the fresh, terminated copy
                    // until the linked declaration and its readers expire.
                    let source = crate::compat::cpp_try!(
                        self.arena_
                            .copy_bytes_slice(text)
                            .map_err(AnalyzerFailure::Allocation)
                    );
                    self.arena_
                        .set_ast_stable_slice(asm, |a| a.assembly_storage(), source);
                    Ok(())
                })
            }
            DeclKind::DeductionGuide => {
                self.deduction_guide_declaration(decl.cast::<DeductionGuideDecl>(), scope)
            }
            DeclKind::Access => {
                self.current_access_.set(decl.cast::<AccessDecl>().access);
                Ok(())
            }
            DeclKind::Namespace => self.namespace_definition(decl.cast::<NamespaceDecl>(), scope),
            DeclKind::NamespaceAlias => {
                self.namespace_alias(decl.cast::<NamespaceAliasDecl>(), scope)
            }
            DeclKind::UsingDirective => self.using_directive(decl.cast::<UsingDecl>(), scope),
            DeclKind::UsingDeclaration => self.using_declaration(decl.cast::<UsingDecl>(), scope),
            DeclKind::Alias => self.alias_declaration(decl.cast::<AliasDecl>(), scope),
            DeclKind::ExplicitInstantiation => {
                self.explicit_instantiation(decl.cast::<ExplicitInstantiationDecl>(), scope)
            }
            DeclKind::Template | DeclKind::ConstrainedTemplate => {
                self.template_declaration(decl.cast::<TemplateDecl>(), scope)
            }
            DeclKind::Concept => self.concept_declaration(decl.cast::<ConceptDecl>().get(), scope),
            DeclKind::Class => self.class_declaration(decl.cast::<ClassDecl>(), scope),
            DeclKind::Enum => self.enum_declaration(decl.cast::<EnumDecl>(), scope),
            DeclKind::StaticAssert => self.static_assertion(decl.cast::<StaticAssertDecl>(), scope),
            DeclKind::SpecialMember => {
                if self.cxx20_.get()
                    && crate::compat::cpp_try!(self.abbreviated_declaration(decl, scope, None))
                {
                    return Ok(());
                }
                self.special_member(decl.cast::<SpecialMemberDecl>(), scope)
            }
            DeclKind::Function => {
                if self.cxx20_.get()
                    && crate::compat::cpp_try!(self.abbreviated_declaration(decl, scope, None))
                {
                    return Ok(());
                }
                self.function_definition(decl.cast::<FunctionDecl>(), scope)
            }
            DeclKind::Simple => {
                if self.cxx20_.get()
                    && crate::compat::cpp_try!(self.abbreviated_declaration(decl, scope, None))
                {
                    return Ok(());
                }
                self.simple_declaration(decl.cast::<SimpleDecl>(), scope)
            }
            DeclKind::Linkage => {
                let linkage = decl.cast::<LinkageDecl>();
                let saved_c = self.c_language_.get();
                let saved_extern = self.linkage_extern_.get();
                let saved_specified = self.linkage_specified_.get();
                self.c_language_.set(linkage.language.bytes() == b"C");
                self.linkage_extern_.set(!linkage.braced);
                self.linkage_specified_.set(true);
                crate::compat::cpp_try!(self.declarations(&linkage.get().declarations, scope));
                self.c_language_.set(saved_c);
                self.linkage_extern_.set(saved_extern);
                self.linkage_specified_.set(saved_specified);
                Ok(())
            }
            DeclKind::BitField => self.simple_declaration(decl.cast::<SimpleDecl>(), scope),
            _ => Ok(()),
        }
    }
}
impl<'a> Analyzer<'a> {
    #[cold]
    #[inline(never)]
    pub(super) fn alias_declaration(
        &self,
        decl_node: Node<'a, AliasDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl = decl_node.get();
        crate::compat::cpp_try!(self.reject_noreturn(
            decl.attributes.get(),
            c"noreturn attribute on an alias-declaration",
        ));
        if self.template_scope_.get().is_some_and(|ts| ts == scope) {
            return self.declare_alias_template(decl_node, scope);
        }
        let type_id = decl.r#type.get().must().get();
        let mut specs = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            type_id.specifiers.view(),
            scope,
            &mut specs,
            false,
            false,
        ));
        if self.deferred_reserved_call() {
            return Ok(());
        }
        if specs.r#type.is_none() {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"alias-declaration without a type"),
            ));
        }
        if !specs.mode_specifiers.is_empty() {
            self.filter_mode_alias(&mut specs);
        }
        let info = crate::compat::cpp_try!(self.declarator(
            type_id.declarator.get().map(RefNode::get),
            specs.r#type,
            scope,
            decl.base_.location,
            if specs.mode_specifiers.is_empty() {
                None
            } else {
                Some(&specs)
            },
            DeclaratorUse::TypeId,
        ));
        let ty = info.r#type;
        if (specs.r#type.map(ptr::from_ref) == self.auto_placeholder_ref().map(ptr::from_ref)
            || specs.r#type.map(ptr::from_ref)
                == self.decltype_auto_placeholder_ref().map(ptr::from_ref))
            && self.holds_auto(ty)
        {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"alias-declaration without a type"),
            ));
        }
        crate::compat::cpp_try!(self.check_type_packs(ty, decl.base_.location));
        if info.virt_suffix.is_some() || specs.is_virtual {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a virt-specifier or virtual in an alias-declaration"),
            ));
        }
        if !self.cxx17_.get()
            && Self::DeclaratorSpecifiesExceptions(type_id.declarator.get().map(RefNode::get))
        {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"an exception-specification in an alias-declaration"),
            ));
        }
        if let Some(declared) = specs.declared
            && specs.defines
            && declared.name.get().is_null()
        {
            crate::compat::cpp_try!(self.name_unnamed_type(&mut specs, None, scope));
        }
        let name = DeclaredName {
            key: decl.name.get(),
            label: None,
            kind: NameComponentKind::Identifier,
        };
        let declared_binding = crate::compat::cpp_try!(self.declare_typedef(
            &name,
            ty.must(),
            scope,
            decl.base_.location,
            false,
        ));
        self.arena_.set_ast_link_graph(
            decl_node,
            |d| &d.declared,
            declared_binding.map(ArenaNode::as_graph_ref),
        );
        let mut packed = false;
        let mut no_inline = false;
        let aligned = if let Some(attrs) = decl.attributes.get()
            && self.template_depth_.get() == 0
        {
            crate::compat::cpp_try!(self.attribute_alignment(
                Some(attrs),
                Some(scope),
                Some(&mut packed),
                Some(&mut no_inline),
                false,
            ))
        } else {
            0
        };
        if aligned != 0
            || (specs.alias_alignment != 0
                && ty.map(ptr::from_ref) == specs.r#type.map(ptr::from_ref))
        {
            crate::compat::cpp_try!(self.record_alias_alignment(
                &specs,
                decl.declared.get().must(),
                aligned,
            ));
        }
        Ok(())
    }
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub(super) fn template_declaration(
        &self,
        decl: Node<'a, TemplateDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let inner = decl.get().declaration.get().must();
        // Kind Simple exactly, as the C++ tests: a bit-field declaration (kind
        // BitField) shares SimpleDecl's record and is diagnosed later.
        if inner.kind == DeclKind::Simple
            && let Some(simple) = inner.downcast::<SimpleDecl>()
            && simple.declarators.len() > 1
        {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a template declaration must declare a single entity"),
            ));
        }
        if self.cxx20_.get()
            && crate::compat::cpp_try!(self.abbreviated_declaration(inner, scope, Some(decl)))
        {
            return Ok(());
        }
        let param_list = decl.get().parameters.get().must();
        if param_list.parameters.is_empty() {
            if TemplateConstraintNode(decl).is_some() {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(c"an explicit specialization cannot have a requires-clause"),
                ));
            }
            return self.explicit_specialization(decl, scope);
        }
        let decl_scope = self.declaration_scope(scope.as_ref());
        let home = decl_scope.kind;
        if home != ScopeKind::Namespace && home != ScopeKind::Class {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a template declared in a block scope"),
            ));
        }
        let closure = if home == ScopeKind::Class {
            self.graph_
                .closure_facts_ref(decl_scope.entity.ptr().cast())
        } else {
            None
        };
        let mut s = Some(decl_scope);
        while home == ScopeKind::Class
            && let Some(cur) = s
            && cur.kind != ScopeKind::Namespace
            && closure.is_none_or(|c| c.lambda.is_null())
        {
            if cur.kind == ScopeKind::Block || cur.kind == ScopeKind::Function {
                return Err(Self::error(
                    self,
                    decl.base_.location,
                    Message::new(c"a member template of a local class"),
                ));
            }
            s = cur.parent.get();
        }
        if self.c_language_.get() && home == ScopeKind::Namespace {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a template with C language linkage"),
            ));
        }
        let parameters = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::TemplateParameters,
            Some(scope),
            Some(scope),
            None,
            None,
        ));
        let mut entities = Vec::new();
        let namespace_friend = home == ScopeKind::Class
            && Self::FriendDeclaration(inner)
            && !Self::templated_class(Some(decl_scope));
        let saved_home = self.placeholder_home_.get();
        let saved_friend = self.namespace_friend_class_.get();
        if namespace_friend {
            self.namespace_friend_class_.set(Some(decl_scope));
        }
        self.placeholder_home_.set(crate::compat::cpp_try!(
            self.member_template_home(decl, scope)
        ));
        crate::compat::cpp_try!(self.template_parameters(
            param_list,
            parameters,
            true,
            Some(&mut entities),
            if namespace_friend { 0 } else { -1 },
        ));
        self.placeholder_home_.set(saved_home);
        let saved_list = self.template_list_.get();
        let saved_scope = self.template_scope_.get();
        let saved_owner = self.template_owner_.get();
        self.template_entities_.swap(&mut entities);
        self.template_list_.set(Some(param_list));
        self.template_scope_.set(Some(parameters));
        if let Some(clause) = TemplateConstraintNode(decl) {
            crate::compat::cpp_try!(self.template_clause_index_.set(
                parameters.as_ptr().cast(),
                self.template_clauses_.len() as u32
            ));
            crate::compat::cpp_try!(self.template_clauses_.push(clause));
        }
        self.template_owner_.set(
            crate::compat::cpp_try!(self.qualifying_template(inner, parameters, None))
                .map(|c| self.class_node(c)),
        );
        let mut i = 0;
        while self.template_owner_.get().is_some() && i < param_list.parameters.len() {
            let parameter = param_list.get().parameters.get_node(i).must();
            if !parameter.default_type.is_null() || !parameter.default_value.is_null() {
                return Err(Self::error(
                    self,
                    parameter.location,
                    Message::new(
                        c"a default template argument on a member defined outside its class template",
                    ),
                ));
            }
            i += 1;
        }
        self.template_depth_
            .set(self.template_depth_.get().wrapping_add(1));
        crate::compat::cpp_try!(self.declaration(inner, parameters));
        self.template_depth_
            .set(self.template_depth_.get().wrapping_sub(1));
        self.namespace_friend_class_.set(saved_friend);
        self.template_list_.set(saved_list);
        self.template_scope_.set(saved_scope);
        self.template_owner_.set(saved_owner);
        self.template_entities_.swap(&mut entities);
        Ok(())
    }

    pub(super) fn FriendDeclaration(decl: Node<'_, Decl>) -> bool {
        // Kind Simple exactly, as the C++ tests: a bit-field declaration (kind
        // BitField) shares SimpleDecl's record and has no specifiers here.
        let specs = if decl.kind == DeclKind::Simple
            && let Some(simple) = decl.downcast::<SimpleDecl>()
        {
            Some(simple.get().specifiers.as_slice())
        } else if let Some(func) = decl.downcast::<FunctionDecl>() {
            Some(func.get().specifiers.as_slice())
        } else {
            decl.downcast::<SpecialMemberDecl>()
                .map(|special| special.get().specifiers.as_slice())
        };
        let Some(specs) = specs else {
            return false;
        };
        for spec in specs {
            if spec.kind == DeclSpecKind::Keyword && spec.keyword == TokenKind::KW_FRIEND {
                return true;
            }
        }
        false
    }

    #[inline(never)]
    pub(super) fn template_parameters(
        &self,
        list: RefNode<'a, TemplateParameterList>,
        scope: ArenaNode<'a, Scope>,
        declare: bool,
        mut out: Option<&mut Vec<ArenaNode<'a, TemplateParameterEntity>>>,
        base_depth: i32,
    ) -> Result<(), AnalyzerFailure> {
        let mut depth = 0u32;
        let scope_ref = scope.as_ref();
        let mut enclosing = scope_ref.parent.get();
        while base_depth < 0
            && let Some(cur) = enclosing
        {
            depth = depth.wrapping_add(cur.lists.get() as u32);
            enclosing = cur.parent.get();
        }
        if base_depth >= 0 {
            depth = base_depth as u32;
        }
        let mut index = 0u32;
        for i in 0..list.parameters.len() {
            let parameter_node = list.get().parameters.get_node(i).must();
            let parameter = parameter_node.get();
            let template_template = parameter.kind == TemplateParameterKind::Template;
            let non_type = parameter.kind == TemplateParameterKind::NonType;
            if !self.cxx17_.get() && template_template && parameter.key == TokenKind::KW_TYPENAME {
                return Err(Self::error(
                    self,
                    parameter.location,
                    Message::new(c"a template template-parameter introduced by typename"),
                ));
            }
            let mut own_head: Option<ArenaNode<'a, super::template_records_h::TemplateHead>> = None;
            if template_template {
                let own = crate::compat::cpp_try!(self.new_scope_node(
                    ScopeKind::TemplateParameters,
                    Some(scope),
                    None,
                    None,
                    None,
                ));
                Scope::set_dumped(own.as_ref(), false);
                let mut inner = Vec::new();
                let inner_params = parameter.parameters.get().must();
                crate::compat::cpp_try!(self.template_parameters(
                    inner_params,
                    own,
                    false,
                    Some(&mut inner),
                    if base_depth >= 0 {
                        base_depth.wrapping_add(1)
                    } else {
                        -1
                    },
                ));
                own_head = Some(crate::compat::cpp_try!(self.template_head(
                    inner_params.get(),
                    own,
                    &inner,
                )));
            }
            let mut name = parameter.name.get();
            let mut value_type: Option<&'a Type> = None;
            if non_type {
                name = TemplateParameterName(parameter);
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_add(1));
                value_type = Some(crate::compat::cpp_try!(
                    self.non_type_parameter_type(parameter, scope)
                ));
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_sub(1));
            }
            if let Some(name) = name
                && self.names_.find(scope_ref, name).is_some()
            {
                return Err(Self::error(
                    self,
                    parameter.location,
                    Message::new(c"template parameter redeclared"),
                ));
            }
            if declare && name.is_some() && scope_ref.parent.get().is_some() {
                crate::compat::cpp_try!(self.check_template_parameter_name(
                    scope_ref.parent.get(),
                    name,
                    parameter.location,
                ));
            }
            if declare
                && !template_template
                && let Some(default_type) = parameter.default_type.get()
            {
                crate::compat::cpp_try!(self.default_template_argument_names(default_type, scope));
            }
            if declare
                && template_template
                && let Some(default_type) = parameter.default_type.get()
            {
                let mut expansion = false;
                let tmpl_name = Self::PlainTemplateTypeName(default_type.get(), &mut expansion);
                let tmpl_name = if expansion { None } else { tmpl_name };
                if tmpl_name.is_none()
                    || crate::compat::cpp_try!(self.template_name_argument(
                        tmpl_name.must().get(),
                        scope,
                        true,
                    ))
                    .is_none()
                {
                    return Err(Self::error(
                        self,
                        parameter.location,
                        Message::new(c"a template template-parameter's default names no template"),
                    ));
                }
            }
            if declare && !parameter.default_value.is_null() {
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_add(1));
                crate::compat::cpp_try!(self.expression_walk(
                    parameter.default_value.get(),
                    scope,
                    false,
                ));
                self.template_depth_
                    .set(self.template_depth_.get().wrapping_sub(1));
            }
            let pack = Self::TemplateParameterPack(parameter);
            Scope::set_has_parameter_packs(
                scope_ref,
                Scope::has_parameter_packs(scope_ref) || pack,
            );
            if pack && (!parameter.default_type.is_null() || !parameter.default_value.is_null()) {
                return Err(Self::error(
                    self,
                    parameter.location,
                    Message::new(c"a template parameter pack with a default argument"),
                ));
            }
            let entity = crate::compat::cpp_try!(self.new_entity_node::<TemplateParameterEntity>(
                EntityKind::TemplateParameter,
                name,
                Some(scope),
                None,
            ));
            let entity_ref = entity.as_ref();
            entity_ref.template_template.set(template_template);
            entity_ref.non_type.set(non_type);
            entity_ref.pack.set(pack);
            entity.set_link_ref(|e| &e.value_type, value_type);
            entity_ref.depth.set(depth as u16);
            entity_ref.index.set(index as u16);
            index = index.wrapping_add(1);
            entity.set_same_link(|e| &e.template_head, own_head);
            let canonical = if template_template {
                crate::compat::cpp_try!(self.positional_template_parameter(
                    depth,
                    entity_ref.index.get() as u32,
                    pack,
                    own_head.must(),
                ))
            } else {
                crate::compat::cpp_try!(self.positional_parameter(
                    depth,
                    entity_ref.index.get() as u32,
                    non_type,
                    pack,
                ))
            };
            entity.set_same_link(|e| &e.canonical, Some(canonical));
            let param_ty = crate::compat::cpp_try!(self.types_.named(
                if template_template {
                    TypeKind::TemplateTemplateParameter
                } else {
                    TypeKind::TemplateParameter
                },
                entity.upcast(),
            ));
            entity.set_link_ref(|e| &e.base.r#type, Some(param_ty));
            if let Some(out) = out.as_deref_mut() {
                crate::compat::cpp_try!(vector::push(out, entity));
            }
            let Some(name) = name else {
                continue;
            };
            let binding = if non_type {
                crate::compat::cpp_try!(self.new_binding_node(
                    BindingKind::TemplateValue,
                    Some(name),
                    Some(entity.upcast()),
                    value_type,
                ))
            } else {
                crate::compat::cpp_try!(self.new_binding_node(
                    BindingKind::Type,
                    Some(name),
                    Some(entity.upcast()),
                    Some(param_ty),
                ))
            };
            Binding::set_hidden(binding.as_ref(), !declare || non_type);
            Self::print_in_node(scope, binding);
            crate::compat::cpp_try!(Self::declare_in(self, scope, binding));
        }
        Ok(())
    }

    pub(super) fn non_type_parameter_type(
        &self,
        parameter: &'a TemplateParameter,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<&'a Type, AnalyzerFailure> {
        let mut specs = Specifiers::zeroed();
        crate::compat::cpp_try!(self.specifiers(
            parameter.specifiers.view(),
            scope,
            &mut specs,
            false,
            self.cxx20_.get(),
        ));
        if specs.r#type.is_none() {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"non-type template parameter without a type"),
            ));
        }
        let saved_auto = self.auto_declarator_.get();
        self.auto_declarator_
            .set(self.cxx17_.get() && self.holds_auto(specs.r#type));
        let info = crate::compat::cpp_try!(self.declarator_without_pack(
            parameter.declarator.get().map(RefNode::get),
            specs.r#type,
            scope,
            parameter.location,
            None,
            DeclaratorUse::Parameter,
        ));
        self.auto_declarator_.set(saved_auto);
        if !self.cxx17_.get()
            && (specs.r#type.map(ptr::from_ref) == self.auto_placeholder_ref().map(ptr::from_ref)
                || specs.r#type.map(ptr::from_ref)
                    == self.decltype_auto_placeholder_ref().map(ptr::from_ref))
            && self.holds_auto(info.r#type)
        {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"non-type template parameter without a type"),
            ));
        }
        let mut ty = info.r#type.must().unqualified_type();
        if ty.kind == TypeKind::Array {
            ty = crate::compat::cpp_try!(self.types_.pointer(ty.element_type().must()));
        } else if ty.kind == TypeKind::Function {
            ty = crate::compat::cpp_try!(self.types_.pointer(ty));
        }
        if (self.cxx17_.get() && self.holds_auto(Some(ty))) || self.dependent_type(ty) {
            return Ok(ty);
        }
        if !super::integral_arithmetic_h::IsIntegralType(ty)
            && ty.kind != TypeKind::Enum
            && !super::template_addresses_cpp::AddressParameterType(ty)
            && (!self.cxx20_.get()
                || (specs.deduction.is_none()
                    && !crate::compat::cpp_try!(self.structural_class_type(ty))))
        {
            return Err(Self::error(
                self,
                parameter.location,
                Message::new(c"a non-type template parameter of a type 14.1p4 does not allow"),
            ));
        }
        Ok(ty)
    }

    #[cold]
    #[inline(never)]
    pub(super) fn static_assertion(
        &self,
        decl_node: Node<'a, StaticAssertDecl>,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let decl = decl_node.get();
        if self.semantic() && decl.independent_condition.get() && decl.condition_checked.get() {
            return Ok(());
        }
        if decl.has_message && decl.user_defined_message {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"a static_assert message that is not a string literal"),
            ));
        }
        if self.template_depth_.get() != 0 {
            crate::compat::cpp_try!(self.expression_walk(decl.condition.get(), scope, false,));
            if self.semantic() && !self.failed() {
                decl.independent_condition.set(
                    !crate::compat::cpp_try!(self.instantiation_dependent(
                        decl.condition.get(),
                        scope.as_ref(),
                        true,
                    )) && crate::compat::cpp_try!(
                        self.is_fixed_expression(decl.condition.get(), scope)
                    ),
                );
            }
            return Ok(());
        }
        let mut value = super::semantic_types_h::Constant::zero();
        if self.c_source_.get() && self.semantic() {
            let cond = decl.condition.get().must();
            self.constant_operand(cond, scope, true)?;
            if !self.integer_constant_expression(
                cond,
                Some(scope),
                &mut value,
                true,
                None,
                false,
            )? {
                return Ok(());
            }
        } else if self.semantic() {
            let cond = decl.condition.get().must();
            let deferred = self.with_body_context_if_null(
                BodyContext::zeroed,
                || -> Result<bool, AnalyzerFailure> {
                    crate::compat::cpp_try!(self.typed_value(Some(cond), scope));
                    if self.deferred_reserved_call() {
                        return Ok(true);
                    }
                    if super::integral_arithmetic_h::IsScopedEnumeration(
                        cond.get().facts.get().must().r#type.get().must(),
                    ) {
                        return Err(Self::error(
                            self,
                            cond.location,
                            Message::new(c"a scoped enumeration value does not convert to bool"),
                        ));
                    }
                    crate::compat::cpp_try!(self.convert_to_bool(cond));
                    Ok(false)
                },
            )?;
            if deferred {
                return Ok(());
            }
            crate::compat::cpp_try!(self.converted_constant(Some(cond), &mut value, true));
        } else {
            crate::compat::cpp_try!(self.constant_value(
                decl.condition.get(),
                Some(scope),
                &mut value,
                true,
            ));
        }
        let value_type = value.r#type.must();
        if value_type.kind == TypeKind::Enum && value_type.enum_entity().must().scoped.get() {
            return Err(Self::error(
                self,
                decl.condition.get().must().location,
                Message::new(c"a scoped enumeration value does not convert to bool"),
            ));
        }
        if value.bits == 0 {
            return Err(Self::error(
                self,
                decl.base_.location,
                Message::new(c"static assertion failed"),
            ));
        }
        if self.semantic() && decl.independent_condition.get() {
            decl.condition_checked.set(true);
        }
        Ok(())
    }
}
impl<'a> Analyzer<'a> {
    #[inline(never)]
    pub fn analyze(
        this: &crate::compat::initialized_fields::Stationary<'_, Self>,
        unit: super::ast_record_contracts::ParsedTree<'a>,
    ) -> Result<(), AnalyzerFailure> {
        this.shared_ref().analyze_inner(unit)
    }

    #[inline(always)]
    fn analyze_inner(
        &self,
        unit: super::ast_record_contracts::ParsedTree<'a>,
    ) -> Result<(), AnalyzerFailure> {
        let unit = unit.as_node().get();
        let marker = 0u8;
        self.stack_base_.set(ptr::addr_of!(marker) as usize);
        let global = crate::compat::cpp_try!(self.new_entity_node::<NamespaceEntity>(
            EntityKind::Namespace,
            None,
            None,
            None,
        ));
        let scope = crate::compat::cpp_try!(self.new_scope_node(
            ScopeKind::Namespace,
            None,
            None,
            Some(global.upcast()),
            Some(BorrowedCStr::new(c"<global>")),
        ));
        global.set_same_link(|g| &g.scope, Some(scope));
        self.graph_.set_global(scope);
        if !self.c_source_.get() {
            let nullptr_ty = self.types_.fundamental_ref(FundamentalType::NullptrT);
            let predeclared = crate::compat::cpp_try!(self.new_entity_node::<Entity>(
                EntityKind::Typedef,
                self.nullptr_t_.get(),
                Some(scope),
                nullptr_ty,
            ));
            let binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::TypeAlias,
                self.nullptr_t_.get(),
                Some(predeclared),
                nullptr_ty,
            ));
            Binding::set_hidden(binding.as_ref(), true);
            crate::compat::cpp_try!(Self::declare_in(self, scope, binding));
        }
        let wide = [
            (c"__int128", FundamentalType::Int128),
            (c"__int128_t", FundamentalType::Int128),
            (c"__uint128_t", FundamentalType::UnsignedInt128),
            (c"_Float16", FundamentalType::Float16),
            (c"_Float32", FundamentalType::Float32),
            (c"_Float64", FundamentalType::Float64),
            (c"_Float128", FundamentalType::Float128),
            (c"_Float32x", FundamentalType::Float32x),
            (c"_Float64x", FundamentalType::Float64x),
            (c"__float128", FundamentalType::GnuFloat128),
            (c"__bf16", FundamentalType::BFloat16),
            (c"__fp16", FundamentalType::StorageHalf),
        ];
        for (spelling, ty) in wide {
            let identifier = crate::compat::cpp_try!(self.special_key_ref(spelling));
            let wide_ty = self.types_.fundamental_ref(ty);
            let wide_type = crate::compat::cpp_try!(self.new_entity_node::<Entity>(
                EntityKind::Typedef,
                Some(identifier),
                Some(scope),
                wide_ty,
            ));
            let wide_binding = crate::compat::cpp_try!(self.new_binding_node(
                BindingKind::TypeAlias,
                Some(identifier),
                Some(wide_type),
                wide_ty,
            ));
            Binding::set_hidden(wide_binding.as_ref(), true);
            crate::compat::cpp_try!(Self::declare_in(self, scope, wide_binding));
        }
        let void_ty = self.types_.fundamental_ref(FundamentalType::Void).must();
        let void_pointer = crate::compat::cpp_try!(self.types_.pointer(void_ty));
        let size_type = self
            .types_
            .fundamental_ref(FundamentalType::UnsignedLongInt)
            .must();
        let allocate_type = crate::compat::cpp_try!(self.types_.function(
            void_pointer,
            &[size_type],
            false,
            0,
            RefQualifier::None,
        ));
        let free_type = crate::compat::cpp_try!(self.types_.function(
            void_ty,
            &[void_pointer],
            false,
            0,
            RefQualifier::None,
        ));
        crate::compat::cpp_try!(self.predeclare_allocation(
            TokenKind::KW_NEW,
            false,
            allocate_type,
            AllocationRole::New,
            scope,
        ));
        crate::compat::cpp_try!(self.predeclare_allocation(
            TokenKind::KW_NEW,
            true,
            allocate_type,
            AllocationRole::NewArray,
            scope,
        ));
        crate::compat::cpp_try!(self.predeclare_allocation(
            TokenKind::KW_DELETE,
            false,
            free_type,
            AllocationRole::Delete,
            scope,
        ));
        crate::compat::cpp_try!(self.predeclare_allocation(
            TokenKind::KW_DELETE,
            true,
            free_type,
            AllocationRole::DeleteArray,
            scope,
        ));
        self.demand_epoch_
            .set(self.demand_epoch_.get().wrapping_add(1));
        self.root_epoch_.set(self.demand_epoch_.get());
        self.current_epoch_.set(self.root_epoch_.get());
        crate::compat::cpp_try!(self.declarations(&unit.declarations, scope));
        if self.c_source_.get() {
            self.finish_c_tentative_definitions()?;
            self.finish_c_function_constraints()?;
        }
        if !self.semantic() {
            crate::compat::cpp_try!(self.check_pending_exceptions());
        }
        if self.semantic() {
            crate::compat::cpp_try!(self.check_defaulted_constexprs());
            crate::compat::cpp_try!(self.check_pending_exceptions());
            for i in 0..self.named_instantiations_.len() {
                let named = self.named_instantiations_.at(i);
                let function_node = named.function;
                let function = function_node.as_ref();
                let deleted = function.deleted.get()
                    || function.primary.get().is_some_and(|p| p.deleted.get())
                    || pattern_ref(function).is_some_and(|p| p.deleted.get());
                if !deleted
                    && !Self::InstantiationSuppressed_function(function)
                    && !crate::compat::cpp_try!(self.instantiate_definition(function_node))
                {
                    return Err(Self::error(
                        self,
                        named.location,
                        Message::new(
                            c"an explicit instantiation definition of a function whose definition is not available",
                        ),
                    ));
                }
            }
            let mut i = 0;
            while i < self.demanded_definitions_.len() {
                let function_node = self.demanded_definitions_.at(i);
                let function = function_node.as_ref();
                if !function.deleted.get()
                    && !function.implicit.get()
                    && !function.defaulted.get()
                    && !Self::InstantiationSuppressed_function(function)
                {
                    crate::compat::cpp_try!(self.instantiate_definition(function_node));
                }
                i += 1;
            }
            crate::compat::cpp_try!(self.check_immediate_names());
        }
        Ok(())
    }

    pub(super) fn predeclare_allocation(
        &self,
        op: TokenKind,
        array: bool,
        ty: &'a Type,
        role: AllocationRole,
        scope: ArenaNode<'a, Scope>,
    ) -> Result<(), AnalyzerFailure> {
        let token = super::token_kind_h::TokenKindSpelling(op).to_bytes();
        let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"operator"));
        crate::compat::cpp_try!(spelling.append(token));
        crate::compat::cpp_try!(spelling.append(if array { b"[]" } else { b"" }));
        let name = crate::compat::cpp_try!(self.special_key_ref(spelling.as_c_str()));
        let function = crate::compat::cpp_try!(self.new_entity_node::<FunctionEntity>(
            EntityKind::Function,
            Some(name),
            Some(scope),
            Some(ty),
        ));
        let mut label = crate::compat::cpp_try!(ByteString::from_bytes(b"operator "));
        crate::compat::cpp_try!(label.append(token));
        crate::compat::cpp_try!(label.append(if array { b"[]" } else { b"" }));
        let copied_label = crate::compat::cpp_try!(self.copy_label_bytes(label.as_bytes()));
        function.set_cstr_link(|f| &f.label, Some(copied_label));
        let sig = crate::compat::cpp_try!(self.signature_of(ty));
        function.set_link_ref(|f| &f.signature, Some(sig));
        let function_ref = function.as_ref();
        function_ref.is_operator.set(true);
        function_ref.operator_token.set(op);
        function_ref.operator_array.set(array);
        function_ref.nothrow.set(op == TokenKind::KW_DELETE);
        function_ref.exception_spec.set(true);
        function_ref.allocation.set(role);
        let binding = crate::compat::cpp_try!(self.new_binding_node(
            BindingKind::Function,
            Some(name),
            Some(function.upcast()),
            Some(ty),
        ));
        Binding::set_hidden(binding.as_ref(), true);
        crate::compat::cpp_try!(Self::declare_in(self, scope, binding));
        Ok(())
    }
}

impl<'a> Analyzer<'a> {
    pub(super) fn default_parameter_declaration_scope(
        &self,
        mut scope: &'a super::semantic_graph_h::Scope,
    ) -> &'a super::semantic_graph_h::Scope {
        use super::semantic_graph_h::ScopeKind;
        while scope.kind == ScopeKind::TemplateParameters || scope.default_parameters() {
            let next = if scope.default_parameters() {
                self.names_.default_parameter_root(scope).parent.get()
            } else {
                scope.parent.get()
            };
            let Some(next) = next else {
                break;
            };
            scope = next;
        }
        scope
    }
}

#[path = "declarations/namespace_members.rs"]
mod namespace_members;
